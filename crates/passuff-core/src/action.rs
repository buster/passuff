//! Execution of a confirmed merge on a watched pull request.
//!
//! The action service rechecks the confirmed head, the pending action, and the
//! acting account's write permission against the watching account's observation,
//! records the pending action, sends the write request through the acting
//! account's credential, polls a pending asynchronous result to a final result,
//! and records that result. A pending action left by a previous run has no live
//! result to poll, so it settles as unavailable at startup.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use passuff_config::CoreConfig;

use crate::action_api::{ActionError, MergeRequest, PullRequestActions};
use crate::credential::CredentialSource;
use crate::domain::{
    AllowedMergeMethods, MergeResult, MergeStrategy, PendingAction, PullRequestKey,
    WatchedPullRequest, WatcherState,
};
use crate::github::GitHubWriteGateway;
use crate::state::SnapshotStore;

/// The number of poll attempts made after GitHub accepts an asynchronous
/// merge.
const MERGE_POLL_ATTEMPTS: usize = 5;

/// The delay between two attempts at reading a pending merge result.
const MERGE_POLL_INTERVAL: Duration = Duration::from_secs(1);

/// The failed result recorded when a pending merge outlives the poll window.
const MERGE_RESULT_UNAVAILABLE: &str = "merge result unavailable";

/// Executes confirmed merges against GitHub and records their state.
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

    /// Settles actions left pending by a previous run. A restarted service has
    /// no live result to poll, so each pending action becomes the failed result
    /// "merge result unavailable" and its own-merge marker clears.
    pub async fn reconcile_pending(&self) -> Result<(), ActionError> {
        let mut state = self.store.load().await?;
        let mut changed = false;
        for account in state.accounts.values_mut() {
            for pull_request in account.pull_requests.values_mut() {
                if pull_request.pending_action.is_none()
                    && pull_request.current.pending_action.is_none()
                {
                    continue;
                }
                let result = MergeResult::Failed {
                    reason: MERGE_RESULT_UNAVAILABLE.to_string(),
                };
                pull_request.pending_action = None;
                pull_request.current.pending_action = None;
                pull_request.merge_result = Some(result.clone());
                pull_request.current.merge_result = Some(result);
                pull_request.own_merge = false;
                pull_request.current.own_merge = false;
                changed = true;
            }
        }
        if changed {
            self.store.save(&state).await?;
        }
        Ok(())
    }
}

/// The observation a confirmed merge is checked against and sent with.
#[derive(Debug, Clone)]
struct MergeTarget {
    node_id: String,
    head_oid: String,
    stacked: bool,
    pending: bool,
    allowed: AllowedMergeMethods,
}

impl MergeTarget {
    fn from_watched(watched: &WatchedPullRequest) -> Self {
        Self {
            node_id: watched.node_id.clone(),
            head_oid: watched.current.head_oid.clone(),
            stacked: watched.stack.is_some(),
            pending: watched.pending_action.is_some() || watched.current.pending_action.is_some(),
            allowed: watched.allowed_merge_methods,
        }
    }
}

fn is_writer(permission: &str) -> bool {
    matches!(
        permission.to_ascii_uppercase().as_str(),
        "WRITE" | "MAINTAIN" | "ADMIN"
    )
}

/// The watched pull request behind the key in the watching account's own
/// observation.
fn target_for(
    state: &WatcherState,
    watching_account: &str,
    key: &PullRequestKey,
) -> Option<MergeTarget> {
    let entry = key.to_string();
    let watched = state
        .accounts
        .get(watching_account)
        .and_then(|account| account.pull_requests.get(&entry))?;
    Some(MergeTarget::from_watched(watched))
}

/// True when the acting account's own observations report write permission for
/// the repository.
fn account_can_write(state: &WatcherState, account: &str, repository: &str) -> bool {
    state.accounts.get(account).is_some_and(|record| {
        record.pull_requests.values().any(|pull_request| {
            pull_request.repository.eq_ignore_ascii_case(repository)
                && is_writer(&pull_request.current.viewer_permission)
        })
    })
}

/// Records the pending action that pins the confirmed strategy and head.
fn record_pending(
    state: &mut WatcherState,
    key: &PullRequestKey,
    strategy: MergeStrategy,
    confirmed_head: &str,
) {
    let entry = key.to_string();
    let action = PendingAction::Merge {
        strategy,
        confirmed_head: confirmed_head.to_string(),
    };
    for account in state.accounts.values_mut() {
        if let Some(pull_request) = account.pull_requests.get_mut(&entry) {
            pull_request.pending_action = Some(action.clone());
            pull_request.current.pending_action = Some(action.clone());
            pull_request.own_merge = true;
            pull_request.current.own_merge = true;
        }
    }
}

/// Records the final result and clears the pending action on every account that
/// watches the pull request.
fn settle(state: &mut WatcherState, key: &PullRequestKey, result: &MergeResult, own_merge: bool) {
    let entry = key.to_string();
    for account in state.accounts.values_mut() {
        if let Some(pull_request) = account.pull_requests.get_mut(&entry) {
            pull_request.pending_action = None;
            pull_request.current.pending_action = None;
            pull_request.merge_result = Some(result.clone());
            pull_request.current.merge_result = Some(result.clone());
            pull_request.own_merge = own_merge;
            pull_request.current.own_merge = own_merge;
        }
    }
}

#[async_trait]
impl PullRequestActions for ActionService {
    async fn merge(&self, request: &MergeRequest) -> Result<MergeResult, ActionError> {
        let MergeRequest {
            watching_account,
            acting_account,
            key,
            strategy,
            confirmed_head,
        } = request;
        let Some(account_config) = self.config.accounts.get(acting_account) else {
            return Ok(MergeResult::Refused {
                reason: "no acting account".to_string(),
            });
        };
        let mut state = self.store.load().await?;

        let Some(target) = target_for(&state, watching_account, key) else {
            return Ok(MergeResult::Refused {
                reason: "pull request is not watched".to_string(),
            });
        };
        if target.pending {
            return Ok(MergeResult::Refused {
                reason: "a merge is pending".to_string(),
            });
        }
        if target.head_oid != *confirmed_head {
            return Ok(MergeResult::Refused {
                reason: "head changed".to_string(),
            });
        }
        if !target.allowed.allows(*strategy) {
            return Ok(MergeResult::Refused {
                reason: "merge strategy not allowed".to_string(),
            });
        }
        if !account_can_write(&state, acting_account, &key.repository) {
            return Ok(MergeResult::Refused {
                reason: "no acting account".to_string(),
            });
        }

        let token = match self.credentials.resolve(&account_config.credential).await {
            Ok(token) => token,
            Err(error) => {
                let result = MergeResult::Failed {
                    reason: error.to_string(),
                };
                settle(&mut state, key, &result, false);
                self.store.save(&state).await?;
                return Ok(result);
            }
        };

        record_pending(&mut state, key, *strategy, confirmed_head);
        self.store.save(&state).await?;

        let mut result = match self
            .gateway
            .merge(
                &token,
                &account_config.graphql_url,
                key,
                &target.node_id,
                *strategy,
                confirmed_head,
                target.stacked,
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
                result = MergeResult::Failed {
                    reason: MERGE_RESULT_UNAVAILABLE.to_string(),
                };
                break;
            }
            if polls > 0 {
                tokio::time::sleep(MERGE_POLL_INTERVAL).await;
            }
            polls += 1;
            let uuid = uuid.clone();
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
        }

        let own_merge = matches!(result, MergeResult::Merged | MergeResult::Enqueued);
        settle(&mut state, key, &result, own_merge);
        self.store.save(&state).await?;
        Ok(result)
    }
}
