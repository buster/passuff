use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use passuff_config::CoreConfig;

use crate::action_api::{ActionError, PullRequestActions};
use crate::credential::CredentialSource;
use crate::domain::{
    MergeResult, MergeState, MergeStrategy, PendingAction, PrState, PullRequestKey, ReviewDecision,
    WatchedPullRequest, WatcherState,
};
use crate::github::GitHubWriteGateway;
use crate::state::SnapshotStore;

/// How many times a pending asynchronous merge is polled before the result is
/// reported as still pending.
const MERGE_POLL_ATTEMPTS: usize = 5;
/// The wait between asynchronous merge polls.
const MERGE_POLL_INTERVAL: Duration = Duration::from_secs(1);

/// Executes a confirmed merge against the observed state and the GitHub write
/// gateway.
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
        let account_config = self
            .config
            .accounts
            .get(account)
            .ok_or_else(|| ActionError::Message(format!("unknown account {account}")))?;

        let mut state = self.store.load().await?;
        let Some(owner) = owner_account(&state, account, key) else {
            return Ok(MergeResult::Refused {
                reason: "pull request is not watched".to_string(),
            });
        };
        let can_write = account_can_write(&state, account, &key.repository);

        let (stacked, node_id) = {
            let pull_request = state
                .accounts
                .get_mut(&owner)
                .and_then(|entry| entry.pull_requests.get_mut(&key.to_string()))
                .ok_or_else(|| ActionError::Message(format!("{key} is not watched by {owner}")))?;
            if let Some(reason) = merge_blocker(pull_request, strategy, confirmed_head, can_write) {
                return Ok(MergeResult::Refused { reason });
            }
            (pull_request.stack.is_some(), pull_request.node_id.clone())
        };

        let token = match self.credentials.resolve(&account_config.credential).await {
            Ok(token) => token,
            Err(error) => {
                let result = MergeResult::Failed {
                    reason: error.to_string(),
                };
                record_failure(self.store.as_ref(), &mut state, &owner, key, &result).await?;
                return Ok(result);
            }
        };

        let pending = PendingAction::Merge {
            strategy,
            confirmed_head: confirmed_head.to_string(),
        };
        if let Some(pull_request) = state
            .accounts
            .get_mut(&owner)
            .and_then(|entry| entry.pull_requests.get_mut(&key.to_string()))
        {
            pull_request.pending_action = Some(pending.clone());
            pull_request.current.pending_action = Some(pending);
            pull_request.merge_result = None;
            pull_request.current.merge_result = None;
            pull_request.own_merge = true;
            pull_request.current.own_merge = true;
        }
        self.store.save(&state).await?;

        let mut result = match self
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
            .await
        {
            Ok(result) => result,
            Err(error) => MergeResult::Failed {
                reason: error.to_string(),
            },
        };

        let mut polls = 0;
        while let MergeResult::Pending { uuid } = &result {
            if polls >= MERGE_POLL_ATTEMPTS {
                break;
            }
            let uuid = uuid.clone();
            tokio::time::sleep(MERGE_POLL_INTERVAL).await;
            result = match self
                .gateway
                .poll_merge(&token, &account_config.graphql_url, key, &uuid)
                .await
            {
                Ok(result) => result,
                Err(error) => MergeResult::Failed {
                    reason: error.to_string(),
                },
            };
            polls += 1;
        }

        let mut state = self.store.load().await?;
        let Some(pull_request) = state
            .accounts
            .get_mut(&owner)
            .and_then(|entry| entry.pull_requests.get_mut(&key.to_string()))
        else {
            return Err(ActionError::Message(format!(
                "{key} disappeared while merging"
            )));
        };
        record_result(pull_request, &result);
        self.store.save(&state).await?;
        Ok(result)
    }
}

fn owner_account(state: &WatcherState, acting: &str, key: &PullRequestKey) -> Option<String> {
    let key = key.to_string();
    if state
        .accounts
        .get(acting)
        .is_some_and(|account| account.pull_requests.contains_key(&key))
    {
        return Some(acting.to_string());
    }
    state
        .accounts
        .iter()
        .find(|(_, account)| account.pull_requests.contains_key(&key))
        .map(|(label, _)| label.clone())
}

fn account_can_write(state: &WatcherState, account: &str, repository: &str) -> bool {
    state.accounts.get(account).is_some_and(|account_state| {
        account_state.pull_requests.values().any(|pull_request| {
            pull_request.repository.eq_ignore_ascii_case(repository)
                && can_write(&pull_request.current.viewer_permission)
        })
    })
}

/// The reason a confirmed merge must not reach GitHub, or `None` when it may.
fn merge_blocker(
    pull_request: &WatchedPullRequest,
    strategy: MergeStrategy,
    confirmed_head: &str,
    can_write: bool,
) -> Option<String> {
    if pull_request.current.state != PrState::Open {
        return Some(format!(
            "pull request {}",
            state_label(&pull_request.current.state)
        ));
    }
    if pull_request.pending_action.is_some() {
        return Some("a merge is pending".to_string());
    }
    if pull_request.review_decision != ReviewDecision::Approved {
        return Some(format!(
            "review decision {}",
            pull_request.review_decision.label()
        ));
    }
    if pull_request.merge_state != MergeState::Clean {
        return Some(format!("merge state {}", pull_request.merge_state.label()));
    }
    if !pull_request.allowed_merge_methods.allows(strategy) {
        return Some(format!("strategy {} is not allowed", strategy.label()));
    }
    if !can_write {
        return Some("no acting account".to_string());
    }
    if pull_request.current.head_oid != confirmed_head {
        return Some("head changed".to_string());
    }
    None
}

fn record_result(pull_request: &mut WatchedPullRequest, result: &MergeResult) {
    pull_request.merge_result = Some(result.clone());
    pull_request.current.merge_result = Some(result.clone());
    match result {
        MergeResult::Pending { .. } => {}
        MergeResult::Merged | MergeResult::Enqueued => {
            pull_request.pending_action = None;
            pull_request.current.pending_action = None;
        }
        MergeResult::Failed { .. } | MergeResult::Refused { .. } => {
            pull_request.pending_action = None;
            pull_request.current.pending_action = None;
            pull_request.own_merge = false;
            pull_request.current.own_merge = false;
        }
    }
}

async fn record_failure(
    store: &dyn SnapshotStore,
    state: &mut WatcherState,
    owner: &str,
    key: &PullRequestKey,
    result: &MergeResult,
) -> Result<(), ActionError> {
    if let Some(pull_request) = state
        .accounts
        .get_mut(owner)
        .and_then(|entry| entry.pull_requests.get_mut(&key.to_string()))
    {
        record_result(pull_request, result);
        store.save(state).await?;
    }
    Ok(())
}

fn can_write(permission: &str) -> bool {
    matches!(
        permission.to_ascii_uppercase().as_str(),
        "WRITE" | "MAINTAIN" | "ADMIN"
    )
}

fn state_label(state: &PrState) -> &'static str {
    match state {
        PrState::Open => "open",
        PrState::Merged => "merged",
        PrState::Closed => "closed",
    }
}
