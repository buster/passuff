//! Merge actions requested from the inbox.
//!
//! The action service rechecks a confirmed merge against the watching
//! account's observation and the acting account's write permission, records a
//! pending action on every account that watches the pull request, sends the
//! request through the acting account, settles an asynchronous result, and
//! records the final result.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use passuff_config::CoreConfig;
use url::Url;

use crate::action_api::{ActionError, MergeRequest, PullRequestActions};
use crate::credential::CredentialSource;
use crate::domain::{
    MergeResult, MergeState, PendingAction, PrState, PullRequestKey, ReviewDecision,
    WatchedPullRequest, WatcherState,
};
use crate::github::{GitHubError, GitHubWriteGateway};
use crate::state::SnapshotStore;

/// The bounded poll for an asynchronous merge result (R13): five attempts one
/// second apart.
const POLL_ATTEMPTS: u32 = 5;
const POLL_INTERVAL: Duration = Duration::from_secs(1);
/// The failed result reported when the poll window ends without a final
/// result.
const RESULT_UNAVAILABLE: &str = "merge result unavailable";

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

    /// Report a pending action left by a previous run: the merge result is
    /// "merge result unavailable", and the pending action and own-merge marker
    /// clear on every account that watches the pull request (R13).
    pub async fn reconcile_pending(&self) -> Result<(), ActionError> {
        let mut state = self.store.load().await?;
        let stranded: BTreeSet<String> = state
            .accounts
            .values()
            .flat_map(|account| account.pull_requests.iter())
            .filter(|(_, pull_request)| pending_action(pull_request).is_some())
            .map(|(key, _)| key.clone())
            .collect();
        if stranded.is_empty() {
            return Ok(());
        }
        let unavailable = MergeResult::Failed {
            reason: RESULT_UNAVAILABLE.to_string(),
        };
        for key in &stranded {
            record_result(&mut state, key, &unavailable, false);
        }
        self.store.save(&state).await?;
        Ok(())
    }

    async fn perform(&self, request: &MergeRequest) -> Result<MergeResult, ActionError> {
        let mut state = self.store.load().await?;
        let key = request.key.to_string();
        let Some(watched) = state
            .accounts
            .get(&request.watching_account)
            .and_then(|account| account.pull_requests.get(&key))
        else {
            return Ok(MergeResult::Refused {
                reason: "not watched".to_string(),
            });
        };
        if watched.current.state != PrState::Open {
            return Ok(MergeResult::Refused {
                reason: format!("pull request {}", state_label(&watched.current.state)),
            });
        }
        if pending_action(watched).is_some() {
            return Ok(MergeResult::Refused {
                reason: "a merge is pending".to_string(),
            });
        }
        if watched.current.review_decision != ReviewDecision::Approved {
            return Ok(MergeResult::Refused {
                reason: format!(
                    "review decision {}",
                    watched.current.review_decision.label()
                ),
            });
        }
        if watched.current.merge_state != MergeState::Clean {
            return Ok(MergeResult::Refused {
                reason: format!("merge state {}", watched.current.merge_state.label()),
            });
        }
        if watched.current.head_oid != request.confirmed_head {
            return Ok(MergeResult::Refused {
                reason: "head changed".to_string(),
            });
        }
        if !watched
            .current
            .allowed_merge_methods
            .allows(request.strategy)
        {
            return Ok(MergeResult::Refused {
                reason: "strategy not allowed".to_string(),
            });
        }
        if !acting_can_write(&state, request) {
            return Ok(MergeResult::Refused {
                reason: "no acting account".to_string(),
            });
        }
        let node_id = watched.node_id.clone();
        let stacked = watched.stack.is_some();
        let Some(account) = self.config.accounts.get(&request.acting_account) else {
            let reason = format!("account {} is not configured", request.acting_account);
            return self.failed(&mut state, &key, reason).await;
        };

        record_pending(&mut state, &key, request);
        self.store.save(&state).await?;

        let token = match self.credentials.resolve(&account.credential).await {
            Ok(token) => token,
            Err(error) => return self.failed(&mut state, &key, error.to_string()).await,
        };
        let outcome = match self
            .gateway
            .merge(
                &token,
                &account.graphql_url,
                &request.key,
                &node_id,
                request.strategy,
                &request.confirmed_head,
                stacked,
            )
            .await
        {
            Ok(MergeResult::Pending { uuid }) => {
                self.poll_until_settled(&token, &account.graphql_url, &request.key, &uuid)
                    .await
            }
            Ok(result) => result,
            Err(error) => MergeResult::Failed {
                reason: failure_reason(&error),
            },
        };

        // A merged or enqueued request keeps the own-merge marker so the next
        // observation records the state change read without notifying (R9).
        let merged = matches!(outcome, MergeResult::Merged | MergeResult::Enqueued);
        record_result(&mut state, &key, &outcome, merged);
        self.store.save(&state).await?;
        Ok(outcome)
    }

    async fn failed(
        &self,
        state: &mut WatcherState,
        key: &str,
        reason: String,
    ) -> Result<MergeResult, ActionError> {
        let result = MergeResult::Failed { reason };
        record_result(state, key, &result, false);
        self.store.save(state).await?;
        Ok(result)
    }

    /// Poll an asynchronous merge result until it settles or the window ends.
    async fn poll_until_settled(
        &self,
        token: &str,
        graphql_url: &Url,
        key: &PullRequestKey,
        uuid: &str,
    ) -> MergeResult {
        let mut uuid = uuid.to_string();
        for _ in 0..POLL_ATTEMPTS {
            tokio::time::sleep(POLL_INTERVAL).await;
            match self
                .gateway
                .poll_merge(token, graphql_url, key, &uuid)
                .await
            {
                Ok(MergeResult::Pending { uuid: next }) => uuid = next,
                Ok(result) => return result,
                Err(error) => {
                    return MergeResult::Failed {
                        reason: failure_reason(&error),
                    }
                }
            }
        }
        MergeResult::Failed {
            reason: RESULT_UNAVAILABLE.to_string(),
        }
    }
}

#[async_trait]
impl PullRequestActions for ActionService {
    async fn merge(&self, request: &MergeRequest) -> Result<MergeResult, ActionError> {
        self.perform(request).await
    }
}

/// The pending action recorded on either copy of an observation.
fn pending_action(pull_request: &WatchedPullRequest) -> Option<&PendingAction> {
    pull_request
        .pending_action
        .as_ref()
        .or(pull_request.current.pending_action.as_ref())
}

fn can_write(permission: &str) -> bool {
    matches!(
        permission.to_ascii_uppercase().as_str(),
        "WRITE" | "MAINTAIN" | "ADMIN"
    )
}

/// The acting account's write permission, read from that account's own
/// observations of the repository (R3, R14).
fn acting_can_write(state: &WatcherState, request: &MergeRequest) -> bool {
    state
        .accounts
        .get(&request.acting_account)
        .is_some_and(|account| {
            account.pull_requests.values().any(|pull_request| {
                pull_request
                    .repository
                    .eq_ignore_ascii_case(&request.key.repository)
                    && can_write(&pull_request.current.viewer_permission)
            })
        })
}

/// Record the pending action and the own-merge marker on every account that
/// watches the pull request (R4, R9).
fn record_pending(state: &mut WatcherState, key: &str, request: &MergeRequest) {
    let action = PendingAction::Merge {
        strategy: request.strategy,
        confirmed_head: request.confirmed_head.clone(),
    };
    for account in state.accounts.values_mut() {
        let Some(pull_request) = account.pull_requests.get_mut(key) else {
            continue;
        };
        pull_request.pending_action = Some(action.clone());
        pull_request.current.pending_action = Some(action.clone());
        pull_request.merge_result = None;
        pull_request.current.merge_result = None;
        pull_request.own_merge = true;
        pull_request.current.own_merge = true;
    }
}

/// Clear the pending action, record the final result, and set or clear the
/// own-merge marker on every account that watches the pull request (R8, R9,
/// R12, R13).
fn record_result(state: &mut WatcherState, key: &str, result: &MergeResult, own_merge: bool) {
    for account in state.accounts.values_mut() {
        let Some(pull_request) = account.pull_requests.get_mut(key) else {
            continue;
        };
        pull_request.pending_action = None;
        pull_request.current.pending_action = None;
        pull_request.own_merge = own_merge;
        pull_request.current.own_merge = own_merge;
        pull_request.merge_result = Some(result.clone());
        pull_request.current.merge_result = Some(result.clone());
    }
}

fn state_label(state: &PrState) -> &'static str {
    match state {
        PrState::Open => "open",
        PrState::Merged => "merged",
        PrState::Closed => "closed",
    }
}

/// The reported reason for a GitHub failure, without the transport wrapper the
/// inbox already implies.
fn failure_reason(error: &GitHubError) -> String {
    match error {
        GitHubError::Transport(detail) => detail.clone(),
        other => other.to_string(),
    }
}
