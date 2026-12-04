//! The action service: the confirmed merge and branch update requests a
//! consumer may perform on a watched pull request.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use passuff_config::{CoreConfig, CredentialSpec};
use url::Url;

use crate::action_api::{ActionError, BranchUpdateRequest, MergeRequest, PullRequestActions};
use crate::credential::CredentialSource;
use crate::domain::{
    BranchUpdateResult, MergeResult, MergeState, PendingAction, PrState, PullRequestKey,
    ReviewDecision, WatchedPullRequest, WatcherState,
};
use crate::github::{GitHubError, GitHubWriteGateway};
use crate::state::SnapshotStore;

/// The asynchronous merge result is polled at this interval.
const MERGE_POLL_INTERVAL: Duration = Duration::from_secs(1);
/// The asynchronous merge result is polled at most this many times.
const MERGE_POLL_ATTEMPTS: u32 = 5;
/// The failed result when the asynchronous merge result never settles.
const MERGE_RESULT_UNAVAILABLE: &str = "merge result unavailable";
/// The failed result when a branch update is left pending by a previous run.
const BRANCH_UPDATE_RESULT_UNAVAILABLE: &str = "branch update result unavailable";

/// A configured acting account and how to reach GitHub as it.
struct ActingAccount {
    credential: CredentialSpec,
    graphql_url: Url,
}

/// The pull request details a confirmed merge needs once the gate passes.
struct MergeTarget {
    node_id: String,
    stacked: bool,
    acting: ActingAccount,
}

/// The pull request details a confirmed branch update needs once the gate
/// passes.
struct UpdateTarget {
    node_id: String,
    acting: ActingAccount,
}

/// Performs confirmed merge and branch update requests against the stored
/// observations and the GitHub write gateway.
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

    /// Report every pending action left by a previous run as failed and clear
    /// it, so it never blocks a new action.
    pub async fn reconcile_pending(&self) -> Result<(), ActionError> {
        let mut state = self.store.load().await?;
        let mut changed = false;
        for account in state.accounts.values_mut() {
            for pull_request in account.pull_requests.values_mut() {
                let Some(pending) = pull_request
                    .pending_action
                    .clone()
                    .or_else(|| pull_request.current.pending_action.clone())
                else {
                    continue;
                };
                pull_request.pending_action = None;
                pull_request.current.pending_action = None;
                match pending {
                    PendingAction::Merge { .. } => {
                        let result = MergeResult::Failed {
                            reason: MERGE_RESULT_UNAVAILABLE.to_string(),
                        };
                        pull_request.merge_result = Some(result.clone());
                        pull_request.current.merge_result = Some(result);
                        pull_request.own_merge = false;
                        pull_request.current.own_merge = false;
                    }
                    PendingAction::UpdateBranch { .. } => {
                        let result = BranchUpdateResult::Failed {
                            reason: BRANCH_UPDATE_RESULT_UNAVAILABLE.to_string(),
                        };
                        pull_request.branch_update_result = Some(result.clone());
                        pull_request.current.branch_update_result = Some(result);
                    }
                }
                changed = true;
            }
        }
        if changed {
            self.store.save(&state).await?;
        }
        Ok(())
    }

    /// The reason a merge cannot be requested, or the confirmed merge target,
    /// checked against the watching account's observation and the acting
    /// account's write permission.
    fn merge_gate(
        &self,
        state: &WatcherState,
        request: &MergeRequest,
    ) -> Result<MergeTarget, String> {
        let watched = observation(state, &request.watching_account, &request.key)
            .ok_or_else(|| "not watched".to_string())?;
        if watched.current.state != PrState::Open {
            return Err(format!(
                "pull request {}",
                state_label(&watched.current.state)
            ));
        }
        if pending_action(state, &request.key).is_some() {
            return Err("a merge is pending".to_string());
        }
        if watched.current.review_decision != ReviewDecision::Approved {
            return Err(format!(
                "review decision {}",
                watched.current.review_decision.label()
            ));
        }
        if watched.current.merge_state != MergeState::Clean {
            return Err(format!(
                "merge state {}",
                watched.current.merge_state.label()
            ));
        }
        if !watched
            .current
            .allowed_merge_methods
            .allows(request.strategy)
        {
            return Err("no allowed strategy".to_string());
        }
        if watched.current.head_oid != request.confirmed_head {
            return Err("head changed".to_string());
        }
        Ok(MergeTarget {
            node_id: watched.node_id.clone(),
            stacked: watched.stack.is_some(),
            acting: self
                .acting_account(state, &request.acting_account, &request.key.repository)
                .ok_or_else(|| "no acting account".to_string())?,
        })
    }

    /// The reason a branch update cannot be requested, or the confirmed
    /// branch update target, checked against the watching account's
    /// observation and the acting account's write permission.
    fn update_gate(
        &self,
        state: &WatcherState,
        request: &BranchUpdateRequest,
    ) -> Result<UpdateTarget, String> {
        let watched = observation(state, &request.watching_account, &request.key)
            .ok_or_else(|| "not watched".to_string())?;
        if watched.current.state != PrState::Open {
            return Err(format!(
                "pull request {}",
                state_label(&watched.current.state)
            ));
        }
        if pending_action(state, &request.key).is_some() {
            return Err("a merge is pending".to_string());
        }
        if watched.current.merge_state != MergeState::Behind {
            return Err(format!(
                "merge state {}",
                watched.current.merge_state.label()
            ));
        }
        if watched.current.head_oid != request.confirmed_head {
            return Err("head changed".to_string());
        }
        Ok(UpdateTarget {
            node_id: watched.node_id.clone(),
            acting: self
                .acting_account(state, &request.acting_account, &request.key.repository)
                .ok_or_else(|| "no acting account".to_string())?,
        })
    }

    /// A configured acting account whose observations grant write permission
    /// on the repository.
    fn acting_account(
        &self,
        state: &WatcherState,
        account: &str,
        repository: &str,
    ) -> Option<ActingAccount> {
        if !writes_to(state, account, repository) {
            return None;
        }
        self.config
            .accounts
            .get(account)
            .map(|configured| ActingAccount {
                credential: configured.credential.clone(),
                graphql_url: configured.graphql_url.clone(),
            })
    }

    /// Poll an asynchronous merge result until it settles or the attempt
    /// budget is spent.
    async fn settle_merge(
        &self,
        token: &str,
        graphql_url: &Url,
        key: &PullRequestKey,
        mut result: MergeResult,
    ) -> MergeResult {
        let mut polls = 0;
        loop {
            let uuid = match &result {
                MergeResult::Pending { uuid } => uuid.clone(),
                _ => return result,
            };
            if polls == MERGE_POLL_ATTEMPTS {
                return MergeResult::Failed {
                    reason: MERGE_RESULT_UNAVAILABLE.to_string(),
                };
            }
            polls += 1;
            tokio::time::sleep(MERGE_POLL_INTERVAL).await;
            result = match self
                .gateway
                .poll_merge(token, graphql_url, key, &uuid)
                .await
            {
                Ok(result) => result,
                Err(error) => MergeResult::Failed {
                    reason: github_failure_reason(&error),
                },
            };
        }
    }
}

#[async_trait]
impl PullRequestActions for ActionService {
    async fn merge(&self, request: &MergeRequest) -> Result<MergeResult, ActionError> {
        let mut state = self.store.load().await?;
        let target = match self.merge_gate(&state, request) {
            Ok(target) => target,
            Err(reason) => {
                let result = MergeResult::Refused { reason };
                record_merge_refusal(&mut state, &request.key, &result);
                self.store.save(&state).await?;
                return Ok(result);
            }
        };
        let MergeTarget {
            node_id,
            stacked,
            acting,
        } = target;

        let pending = PendingAction::Merge {
            strategy: request.strategy,
            confirmed_head: request.confirmed_head.clone(),
        };
        for_each_observed(&mut state, &request.key, |pull_request| {
            pull_request.pending_action = Some(pending.clone());
            pull_request.current.pending_action = Some(pending.clone());
            pull_request.merge_result = None;
            pull_request.current.merge_result = None;
            pull_request.own_merge = true;
            pull_request.current.own_merge = true;
        });
        self.store.save(&state).await?;

        let result = match self.credentials.resolve(&acting.credential).await {
            Err(error) => MergeResult::Failed {
                reason: error.to_string(),
            },
            Ok(token) => {
                let result = match self
                    .gateway
                    .merge(
                        &token,
                        &acting.graphql_url,
                        &request.key,
                        &node_id,
                        request.strategy,
                        &request.confirmed_head,
                        stacked,
                    )
                    .await
                {
                    Ok(result) => result,
                    Err(error) => MergeResult::Failed {
                        reason: github_failure_reason(&error),
                    },
                };
                self.settle_merge(&token, &acting.graphql_url, &request.key, result)
                    .await
            }
        };

        record_merge_result(&mut state, &request.key, &result);
        self.store.save(&state).await?;
        Ok(result)
    }

    async fn update_branch(
        &self,
        request: &BranchUpdateRequest,
    ) -> Result<BranchUpdateResult, ActionError> {
        let mut state = self.store.load().await?;
        let UpdateTarget { node_id, acting } = match self.update_gate(&state, request) {
            Ok(target) => target,
            Err(reason) => {
                let result = BranchUpdateResult::Refused { reason };
                record_update_refusal(&mut state, &request.key, &result);
                self.store.save(&state).await?;
                return Ok(result);
            }
        };

        let pending = PendingAction::UpdateBranch {
            method: request.method,
            confirmed_head: request.confirmed_head.clone(),
        };
        for_each_observed(&mut state, &request.key, |pull_request| {
            pull_request.pending_action = Some(pending.clone());
            pull_request.current.pending_action = Some(pending.clone());
            pull_request.branch_update_result = None;
            pull_request.current.branch_update_result = None;
        });
        self.store.save(&state).await?;

        let result = match self.credentials.resolve(&acting.credential).await {
            Err(error) => BranchUpdateResult::Failed {
                reason: error.to_string(),
            },
            Ok(token) => {
                match self
                    .gateway
                    .update_branch(
                        &token,
                        &acting.graphql_url,
                        &request.key,
                        &node_id,
                        request.method,
                        &request.confirmed_head,
                    )
                    .await
                {
                    Ok(result) => result,
                    Err(error) => BranchUpdateResult::Failed {
                        reason: github_failure_reason(&error),
                    },
                }
            }
        };

        record_update_result(&mut state, &request.key, &result);
        self.store.save(&state).await?;
        Ok(result)
    }
}

fn same_key(pull_request: &WatchedPullRequest, key: &PullRequestKey) -> bool {
    pull_request.number == key.number
        && pull_request
            .repository
            .eq_ignore_ascii_case(&key.repository)
}

/// The watching account's stored observation of the pull request.
fn observation<'a>(
    state: &'a WatcherState,
    account: &str,
    key: &PullRequestKey,
) -> Option<&'a WatchedPullRequest> {
    state
        .accounts
        .get(account)?
        .pull_requests
        .values()
        .find(|pull_request| same_key(pull_request, key))
}

/// Any pending action on the pull request, whichever account watches it.
fn pending_action<'a>(state: &'a WatcherState, key: &PullRequestKey) -> Option<&'a PendingAction> {
    state
        .accounts
        .values()
        .flat_map(|account| account.pull_requests.values())
        .filter(|pull_request| same_key(pull_request, key))
        .find_map(|pull_request| {
            pull_request
                .pending_action
                .as_ref()
                .or(pull_request.current.pending_action.as_ref())
        })
}

/// A writer is a configured account whose observation of the repository
/// grants write permission.
fn writes_to(state: &WatcherState, account: &str, repository: &str) -> bool {
    state.accounts.get(account).is_some_and(|account| {
        account.pull_requests.values().any(|pull_request| {
            pull_request.repository.eq_ignore_ascii_case(repository)
                && is_writer(&pull_request.current.viewer_permission)
        })
    })
}

fn is_writer(permission: &str) -> bool {
    matches!(
        permission.to_ascii_uppercase().as_str(),
        "WRITE" | "MAINTAIN" | "ADMIN"
    )
}

/// Apply a change to the pull request in every account that observes it.
fn for_each_observed(
    state: &mut WatcherState,
    key: &PullRequestKey,
    mut change: impl FnMut(&mut WatchedPullRequest),
) {
    for account in state.accounts.values_mut() {
        for pull_request in account.pull_requests.values_mut() {
            if same_key(pull_request, key) {
                change(pull_request);
            }
        }
    }
}

fn record_merge_refusal(state: &mut WatcherState, key: &PullRequestKey, result: &MergeResult) {
    for_each_observed(state, key, |pull_request| {
        pull_request.merge_result = Some(result.clone());
        pull_request.current.merge_result = Some(result.clone());
    });
}

fn record_update_refusal(
    state: &mut WatcherState,
    key: &PullRequestKey,
    result: &BranchUpdateResult,
) {
    for_each_observed(state, key, |pull_request| {
        pull_request.branch_update_result = Some(result.clone());
        pull_request.current.branch_update_result = Some(result.clone());
    });
}

fn record_merge_result(state: &mut WatcherState, key: &PullRequestKey, result: &MergeResult) {
    let keep_own_merge = matches!(result, MergeResult::Merged | MergeResult::Enqueued);
    for_each_observed(state, key, |pull_request| {
        pull_request.merge_result = Some(result.clone());
        pull_request.current.merge_result = Some(result.clone());
        pull_request.pending_action = None;
        pull_request.current.pending_action = None;
        if !keep_own_merge {
            pull_request.own_merge = false;
            pull_request.current.own_merge = false;
        }
    });
}

fn record_update_result(
    state: &mut WatcherState,
    key: &PullRequestKey,
    result: &BranchUpdateResult,
) {
    for_each_observed(state, key, |pull_request| {
        pull_request.branch_update_result = Some(result.clone());
        pull_request.current.branch_update_result = Some(result.clone());
        pull_request.pending_action = None;
        pull_request.current.pending_action = None;
    });
}

fn state_label(state: &PrState) -> &'static str {
    match state {
        PrState::Open => "open",
        PrState::Merged => "merged",
        PrState::Closed => "closed",
    }
}

/// The reason a GitHub write failure reports, without the transport prefix.
fn github_failure_reason(error: &GitHubError) -> String {
    match error {
        GitHubError::Transport(message) => message.clone(),
        other => other.to_string(),
    }
}
