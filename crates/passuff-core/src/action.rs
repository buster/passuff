//! Confirmed write actions on watched pull requests.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use passuff_config::CoreConfig;
use url::Url;

use crate::action_api::{ActionError, PullRequestActions};
use crate::credential::CredentialSource;
use crate::domain::{
    MergeResult, MergeState, MergeStrategy, PendingAction, PrState, PullRequestKey, ReviewDecision,
    WatchedPullRequest, WatcherState,
};
use crate::github::{GitHubError, GitHubWriteGateway};
use crate::state::SnapshotStore;

/// How long to wait between reads of an asynchronous merge result.
const MERGE_POLL_INTERVAL: Duration = Duration::from_secs(1);
/// How many times to read an asynchronous merge result before giving up.
const MERGE_POLL_ATTEMPTS: usize = 5;

/// Executes the write actions a consumer confirms on a watched pull request.
pub struct ActionService {
    config: CoreConfig,
    store: Arc<dyn SnapshotStore>,
    gateway: Arc<dyn GitHubWriteGateway>,
    credentials: Arc<dyn CredentialSource>,
}

impl ActionService {
    pub fn new(
        config: CoreConfig,
        store: Arc<dyn SnapshotStore>,
        gateway: Arc<dyn GitHubWriteGateway>,
        credentials: Arc<dyn CredentialSource>,
    ) -> Self {
        Self {
            config,
            store,
            gateway,
            credentials,
        }
    }

    async fn merge_confirmed(
        &self,
        account: &str,
        key: &PullRequestKey,
        strategy: MergeStrategy,
        confirmed_head: &str,
    ) -> Result<MergeResult, ActionError> {
        let Some(account_config) = self.config.accounts.get(account) else {
            return Ok(refused(format!("account {account} is not configured")));
        };
        let key_string = key.to_string();
        let mut state = self.store.load().await?;
        let Some(watched) = watched_pull_request(&state, account, &key_string) else {
            return Ok(refused(format!("{key} is not watched")));
        };
        if watched.pending_action.is_some() || watched.current.pending_action.is_some() {
            return Ok(refused("a merge is pending"));
        }
        if watched.current.state != PrState::Open {
            return Ok(refused(format!(
                "pull request {}",
                state_label(&watched.current.state)
            )));
        }
        if watched.current.review_decision != ReviewDecision::Approved {
            return Ok(refused(format!(
                "review decision {}",
                watched.current.review_decision.label()
            )));
        }
        if watched.current.merge_state != MergeState::Clean {
            return Ok(refused(format!(
                "merge state {}",
                watched.current.merge_state.label()
            )));
        }
        if !watched.allowed_merge_methods.allows(strategy) {
            return Ok(refused(format!(
                "merge strategy {} is not allowed",
                strategy.label()
            )));
        }
        if watched.current.head_oid != confirmed_head {
            return Ok(refused("head changed"));
        }
        if !account_can_write(&state, account, &watched.repository) {
            return Ok(refused("no acting account"));
        }

        let node_id = watched.node_id.clone();
        let stacked = watched.stack.is_some();
        let pending = PendingAction::Merge {
            strategy,
            confirmed_head: confirmed_head.to_string(),
        };
        if let Some(watched) = watched_pull_request_mut(&mut state, account, &key_string) {
            watched.pending_action = Some(pending.clone());
            watched.current.pending_action = Some(pending);
            watched.own_merge = true;
            watched.current.own_merge = true;
        }
        self.store.save(&state).await?;

        let token = match self.credentials.resolve(&account_config.credential).await {
            Ok(token) => token,
            Err(error) => {
                let result = MergeResult::Failed {
                    reason: error.to_string(),
                };
                self.finish(account, &key_string, &result).await?;
                return Ok(result);
            }
        };

        let merged = self
            .gateway
            .merge(
                &token,
                &account_config.graphql_url,
                key,
                &node_id,
                strategy,
                confirmed_head,
                stacked,
            )
            .await;
        let result = match merged {
            Ok(MergeResult::Pending { uuid }) => {
                match self
                    .poll_merge(&token, &account_config.graphql_url, key, uuid)
                    .await
                {
                    Ok(result) => result,
                    Err(error) => MergeResult::Failed {
                        reason: failure_reason(&error),
                    },
                }
            }
            Ok(result) => result,
            Err(error) => MergeResult::Failed {
                reason: failure_reason(&error),
            },
        };
        self.finish(account, &key_string, &result).await?;
        Ok(result)
    }

    async fn poll_merge(
        &self,
        token: &str,
        graphql_url: &Url,
        key: &PullRequestKey,
        uuid: String,
    ) -> Result<MergeResult, GitHubError> {
        let mut uuid = uuid;
        for _ in 0..MERGE_POLL_ATTEMPTS {
            match self
                .gateway
                .poll_merge(token, graphql_url, key, &uuid)
                .await?
            {
                MergeResult::Pending { uuid: next } => {
                    if !next.is_empty() {
                        uuid = next;
                    }
                    tokio::time::sleep(MERGE_POLL_INTERVAL).await;
                }
                result => return Ok(result),
            }
        }
        Ok(MergeResult::Failed {
            reason: "merge result unavailable".to_string(),
        })
    }

    async fn finish(
        &self,
        account: &str,
        key: &str,
        result: &MergeResult,
    ) -> Result<(), ActionError> {
        let mut state = self.store.load().await?;
        if let Some(watched) = watched_pull_request_mut(&mut state, account, key) {
            watched.pending_action = None;
            watched.current.pending_action = None;
            watched.merge_result = Some(result.clone());
            watched.current.merge_result = Some(result.clone());
            if !matches!(result, MergeResult::Merged | MergeResult::Enqueued) {
                watched.own_merge = false;
                watched.current.own_merge = false;
            }
        }
        self.store.save(&state).await?;
        tracing::debug!(pull_request = %key, ?result, "merge result recorded");
        Ok(())
    }
}

#[async_trait]
impl PullRequestActions for ActionService {
    async fn merge(
        &self,
        account: &str,
        key: &PullRequestKey,
        strategy: MergeStrategy,
        confirmed_head: &str,
    ) -> Result<MergeResult, ActionError> {
        self.merge_confirmed(account, key, strategy, confirmed_head)
            .await
    }
}

fn refused(reason: impl Into<String>) -> MergeResult {
    MergeResult::Refused {
        reason: reason.into(),
    }
}

fn failure_reason(error: &GitHubError) -> String {
    match error {
        GitHubError::Transport(reason)
        | GitHubError::Malformed(reason)
        | GitHubError::GraphQl(reason) => reason.clone(),
        other => other.to_string(),
    }
}

fn state_label(state: &PrState) -> &'static str {
    match state {
        PrState::Open => "open",
        PrState::Merged => "merged",
        PrState::Closed => "closed",
    }
}

fn watched_pull_request<'a>(
    state: &'a WatcherState,
    account: &str,
    key: &str,
) -> Option<&'a WatchedPullRequest> {
    state
        .accounts
        .get(account)
        .and_then(|entry| entry.pull_requests.get(key))
        .or_else(|| {
            state
                .accounts
                .values()
                .find_map(|entry| entry.pull_requests.get(key))
        })
}

fn watched_pull_request_mut<'a>(
    state: &'a mut WatcherState,
    account: &str,
    key: &str,
) -> Option<&'a mut WatchedPullRequest> {
    if state
        .accounts
        .get(account)
        .is_some_and(|entry| entry.pull_requests.contains_key(key))
    {
        return state
            .accounts
            .get_mut(account)
            .and_then(|entry| entry.pull_requests.get_mut(key));
    }
    state
        .accounts
        .values_mut()
        .find_map(|entry| entry.pull_requests.get_mut(key))
}

fn account_can_write(state: &WatcherState, account: &str, repository: &str) -> bool {
    state.accounts.get(account).is_some_and(|entry| {
        entry.pull_requests.values().any(|pull_request| {
            pull_request.repository.eq_ignore_ascii_case(repository)
                && matches!(
                    pull_request
                        .current
                        .viewer_permission
                        .to_ascii_uppercase()
                        .as_str(),
                    "WRITE" | "MAINTAIN" | "ADMIN"
                )
        })
    })
}
