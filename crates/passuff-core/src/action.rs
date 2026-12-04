//! The confirmed merge path: recheck what the developer saw, record the
//! request, send it through the acting account, and record the result.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use passuff_config::{CoreConfig, Involvement};

use crate::action_api::{ActionError, BranchUpdateRequest, MergeRequest, PullRequestActions};
use crate::credential::CredentialSource;
use crate::domain::{
    AccountState, BranchUpdateResult, MergeResult, MergeState, PendingAction, PrState,
    PullRequestKey, ReviewDecision, WatchedPullRequest, WatcherState,
};
use crate::github::{GitHubError, GitHubWriteGateway};
use crate::state::SnapshotStore;

/// A pending asynchronous result is read at most this many times, one
/// interval apart, before it is reported unavailable.
const POLL_ATTEMPTS: usize = 5;
const POLL_INTERVAL: Duration = Duration::from_secs(1);
const MERGE_RESULT_UNAVAILABLE: &str = "merge result unavailable";
const BRANCH_UPDATE_RESULT_UNAVAILABLE: &str = "branch update result unavailable";

/// The parts of the watching account's observation a merge request needs.
struct ConfirmedObservation {
    node_id: String,
    stacked: bool,
}

/// The confirmed merge action service.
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

    /// Settle every pending action left by a previous run: the result is
    /// unavailable, the pending action clears, and the own-merge marker clears
    /// so a later external merge notifies.
    pub async fn reconcile_pending(&self) -> Result<(), ActionError> {
        let mut state = self.store.load().await?;
        if !settle_stale_pending(&mut state) {
            return Ok(());
        }
        self.store.save(&state).await?;
        Ok(())
    }

    async fn execute(
        &self,
        request: &MergeRequest,
        confirmed: &ConfirmedObservation,
    ) -> MergeResult {
        let Some(account) = self.config.accounts.get(&request.acting_account) else {
            return MergeResult::Refused {
                reason: "no acting account".to_string(),
            };
        };
        let token = match self.credentials.resolve(&account.credential).await {
            Ok(token) => token,
            Err(error) => {
                return MergeResult::Failed {
                    reason: error.to_string(),
                }
            }
        };
        let result = match self
            .gateway
            .merge(
                &token,
                &account.graphql_url,
                &request.key,
                &confirmed.node_id,
                request.strategy,
                &request.confirmed_head,
                confirmed.stacked,
            )
            .await
        {
            Ok(result) => result,
            Err(error) => {
                return MergeResult::Failed {
                    reason: gateway_failure_reason(&error),
                }
            }
        };
        let mut uuid = match &result {
            MergeResult::Pending { uuid } => uuid.clone(),
            _ => return result,
        };
        for attempt in 0..POLL_ATTEMPTS {
            tokio::time::sleep(POLL_INTERVAL).await;
            match self
                .gateway
                .poll_merge(&token, &account.graphql_url, &request.key, &uuid)
                .await
            {
                Ok(MergeResult::Pending { uuid: next }) => {
                    uuid = next;
                    if attempt + 1 == POLL_ATTEMPTS {
                        return MergeResult::Failed {
                            reason: MERGE_RESULT_UNAVAILABLE.to_string(),
                        };
                    }
                }
                Ok(final_result) => return final_result,
                Err(error) => {
                    return MergeResult::Failed {
                        reason: gateway_failure_reason(&error),
                    }
                }
            }
        }
        MergeResult::Failed {
            reason: MERGE_RESULT_UNAVAILABLE.to_string(),
        }
    }

    async fn execute_branch_update(
        &self,
        token: &str,
        request: &BranchUpdateRequest,
        node_id: &str,
    ) -> BranchUpdateResult {
        let Some(account) = self.config.accounts.get(&request.acting_account) else {
            return BranchUpdateResult::Refused {
                reason: "no acting account".to_string(),
            };
        };
        match self
            .gateway
            .update_branch(
                token,
                &account.graphql_url,
                &request.key,
                node_id,
                request.method,
                &request.confirmed_head,
            )
            .await
        {
            Ok(result) => result,
            Err(error) => BranchUpdateResult::Failed {
                reason: gateway_failure_reason(&error),
            },
        }
    }
}

#[async_trait]
impl PullRequestActions for ActionService {
    async fn merge(&self, request: &MergeRequest) -> Result<MergeResult, ActionError> {
        let mut state = self.store.load().await?;
        let confirmed = match confirm(&self.config, &state, request) {
            Ok(confirmed) => confirmed,
            Err(reason) => return Ok(MergeResult::Refused { reason }),
        };
        record_pending(&mut state, request);
        self.store.save(&state).await?;

        let result = self.execute(request, &confirmed).await;

        let mut state = self.store.load().await?;
        let keep_own_merge = matches!(result, MergeResult::Merged | MergeResult::Enqueued);
        record_result(&mut state, &request.key, &result, keep_own_merge);
        self.store.save(&state).await?;
        Ok(result)
    }

    async fn update_branch(
        &self,
        request: &BranchUpdateRequest,
    ) -> Result<BranchUpdateResult, ActionError> {
        let mut state = self.store.load().await?;
        let node_id = match confirm_branch_update(&self.config, &state, request) {
            Ok(node_id) => node_id,
            Err(reason) => return Ok(BranchUpdateResult::Refused { reason }),
        };
        let Some(account) = self.config.accounts.get(&request.acting_account) else {
            return Ok(BranchUpdateResult::Refused {
                reason: "no acting account".to_string(),
            });
        };
        let token = match self.credentials.resolve(&account.credential).await {
            Ok(token) => token,
            Err(error) => {
                let result = BranchUpdateResult::Failed {
                    reason: error.to_string(),
                };
                record_branch_update_result(&mut state, &request.key, &result);
                self.store.save(&state).await?;
                return Ok(result);
            }
        };
        record_branch_update_pending(&mut state, request);
        self.store.save(&state).await?;

        let result = self.execute_branch_update(&token, request, &node_id).await;

        let mut state = self.store.load().await?;
        record_branch_update_result(&mut state, &request.key, &result);
        self.store.save(&state).await?;
        Ok(result)
    }
}

/// Recheck the confirmed merge against the watching account's observation and
/// the acting account's write permission. A refusal reason is returned when the
/// request must not reach GitHub.
fn confirm(
    config: &CoreConfig,
    state: &WatcherState,
    request: &MergeRequest,
) -> Result<ConfirmedObservation, String> {
    if !config.accounts.contains_key(&request.watching_account) {
        return Err("not watched".to_string());
    }
    if !config.watch.allows_repository(&request.key.repository)
        || config
            .watch
            .ignores(&request.key.repository, request.key.number)
    {
        return Err("not watched".to_string());
    }
    let Some(account) = state.accounts.get(&request.watching_account) else {
        return Err("not watched".to_string());
    };
    let Some(observation) = find_pull_request(account, &request.key) else {
        return Err("not watched".to_string());
    };
    let involvements = recorded_involvements(observation, &account.login);
    if !config.focus.includes(&involvements) {
        return Err("not watched".to_string());
    }
    if observation.pending_action.is_some() || observation.current.pending_action.is_some() {
        return Err("a merge is pending".to_string());
    }
    if observation.current.state != PrState::Open {
        return Err(format!(
            "pull request {}",
            state_label(&observation.current.state)
        ));
    }
    if observation.current.review_decision != ReviewDecision::Approved {
        return Err(format!(
            "review decision {}",
            observation.current.review_decision.label()
        ));
    }
    if observation.current.merge_state != MergeState::Clean {
        return Err(format!(
            "merge state {}",
            observation.current.merge_state.label()
        ));
    }
    if !observation
        .current
        .allowed_merge_methods
        .allows(request.strategy)
    {
        return Err("no allowed strategy".to_string());
    }
    if !can_write(state, &request.acting_account, &request.key.repository) {
        return Err("no acting account".to_string());
    }
    if observation.current.head_oid != request.confirmed_head {
        return Err("head changed".to_string());
    }
    Ok(ConfirmedObservation {
        node_id: observation.node_id.clone(),
        stacked: observation.stack.is_some(),
    })
}

/// Recheck the confirmed branch update against the watching account's
/// observation and the acting account's write permission. A refusal reason is
/// returned when the request must not reach GitHub.
fn confirm_branch_update(
    config: &CoreConfig,
    state: &WatcherState,
    request: &BranchUpdateRequest,
) -> Result<String, String> {
    if !config.accounts.contains_key(&request.watching_account) {
        return Err("not watched".to_string());
    }
    if !config.watch.allows_repository(&request.key.repository)
        || config
            .watch
            .ignores(&request.key.repository, request.key.number)
    {
        return Err("not watched".to_string());
    }
    let Some(account) = state.accounts.get(&request.watching_account) else {
        return Err("not watched".to_string());
    };
    let Some(observation) = find_pull_request(account, &request.key) else {
        return Err("not watched".to_string());
    };
    let involvements = recorded_involvements(observation, &account.login);
    if !config.focus.includes(&involvements) {
        return Err("not watched".to_string());
    }
    if observation.current.state != PrState::Open {
        return Err(format!(
            "pull request {}",
            state_label(&observation.current.state)
        ));
    }
    if observation.current.merge_state != MergeState::Behind {
        return Err(format!(
            "merge state {}",
            observation.current.merge_state.label()
        ));
    }
    if observation.pending_action.is_some() || observation.current.pending_action.is_some() {
        return Err("a merge is pending".to_string());
    }
    if observation.current.head_oid != request.confirmed_head {
        return Err("head changed".to_string());
    }
    if !can_write(state, &request.acting_account, &request.key.repository) {
        return Err("no acting account".to_string());
    }
    Ok(observation.node_id.clone())
}

fn recorded_involvements(pull_request: &WatchedPullRequest, login: &str) -> Vec<Involvement> {
    let mut involvements = pull_request.involvements.clone();
    if involvements.is_empty()
        && !login.is_empty()
        && pull_request.author.eq_ignore_ascii_case(login)
    {
        involvements.push(Involvement::Authored);
    }
    involvements
}

fn can_write(state: &WatcherState, label: &str, repository: &str) -> bool {
    let Some(account) = state.accounts.get(label) else {
        return false;
    };
    account.pull_requests.values().any(|pull_request| {
        pull_request.repository.eq_ignore_ascii_case(repository)
            && is_writer(&pull_request.current.viewer_permission)
    })
}

fn is_writer(permission: &str) -> bool {
    matches!(
        permission.to_ascii_uppercase().as_str(),
        "WRITE" | "MAINTAIN" | "ADMIN"
    )
}

fn find_pull_request<'a>(
    account: &'a AccountState,
    key: &PullRequestKey,
) -> Option<&'a WatchedPullRequest> {
    account
        .pull_requests
        .values()
        .find(|pull_request| matches_key(pull_request, key))
}

fn matches_key(pull_request: &WatchedPullRequest, key: &PullRequestKey) -> bool {
    pull_request.number == key.number
        && pull_request
            .repository
            .eq_ignore_ascii_case(&key.repository)
}

fn state_label(state: &PrState) -> &'static str {
    match state {
        PrState::Open => "open",
        PrState::Merged => "merged",
        PrState::Closed => "closed",
    }
}

fn gateway_failure_reason(error: &GitHubError) -> String {
    match error {
        GitHubError::Transport(message) => message.clone(),
        other => other.to_string(),
    }
}

/// Record the confirmed request and the own-merge marker on every account that
/// watches the pull request.
fn record_pending(state: &mut WatcherState, request: &MergeRequest) {
    let action = PendingAction::Merge {
        strategy: request.strategy,
        confirmed_head: request.confirmed_head.clone(),
    };
    for account in state.accounts.values_mut() {
        for pull_request in account.pull_requests.values_mut() {
            if !matches_key(pull_request, &request.key) {
                continue;
            }
            pull_request.pending_action = Some(action.clone());
            pull_request.current.pending_action = Some(action.clone());
            pull_request.merge_result = None;
            pull_request.current.merge_result = None;
            pull_request.own_merge = true;
            pull_request.current.own_merge = true;
        }
    }
}

/// Record a final result and clear the pending action. A merged or enqueued
/// result keeps the own-merge marker so the next observation records the state
/// change read; every other result clears it so an external merge notifies.
fn record_result(
    state: &mut WatcherState,
    key: &PullRequestKey,
    result: &MergeResult,
    keep_own_merge: bool,
) {
    for account in state.accounts.values_mut() {
        for pull_request in account.pull_requests.values_mut() {
            if !matches_key(pull_request, key) {
                continue;
            }
            pull_request.pending_action = None;
            pull_request.current.pending_action = None;
            pull_request.merge_result = Some(result.clone());
            pull_request.current.merge_result = Some(result.clone());
            if !keep_own_merge {
                pull_request.own_merge = false;
                pull_request.current.own_merge = false;
            }
        }
    }
}

/// Record the confirmed branch update on every account that watches the pull
/// request. The own-merge marker is left unchanged.
fn record_branch_update_pending(state: &mut WatcherState, request: &BranchUpdateRequest) {
    let action = PendingAction::UpdateBranch {
        method: request.method,
        confirmed_head: request.confirmed_head.clone(),
    };
    for account in state.accounts.values_mut() {
        for pull_request in account.pull_requests.values_mut() {
            if !matches_key(pull_request, &request.key) {
                continue;
            }
            pull_request.pending_action = Some(action.clone());
            pull_request.current.pending_action = Some(action.clone());
            pull_request.branch_update_result = None;
            pull_request.current.branch_update_result = None;
        }
    }
}

/// Record a final branch update result and clear the pending action on every
/// account that watches the pull request.
fn record_branch_update_result(
    state: &mut WatcherState,
    key: &PullRequestKey,
    result: &BranchUpdateResult,
) {
    for account in state.accounts.values_mut() {
        for pull_request in account.pull_requests.values_mut() {
            if !matches_key(pull_request, key) {
                continue;
            }
            pull_request.pending_action = None;
            pull_request.current.pending_action = None;
            pull_request.branch_update_result = Some(result.clone());
            pull_request.current.branch_update_result = Some(result.clone());
        }
    }
}

/// Clear every pending action left by a previous run. Returns whether the state
/// changed.
fn settle_stale_pending(state: &mut WatcherState) -> bool {
    let merge_result = MergeResult::Failed {
        reason: MERGE_RESULT_UNAVAILABLE.to_string(),
    };
    let branch_update_result = BranchUpdateResult::Failed {
        reason: BRANCH_UPDATE_RESULT_UNAVAILABLE.to_string(),
    };
    let mut changed = false;
    for account in state.accounts.values_mut() {
        for pull_request in account.pull_requests.values_mut() {
            let pending = pull_request
                .pending_action
                .clone()
                .or_else(|| pull_request.current.pending_action.clone());
            let Some(pending) = pending else {
                continue;
            };
            pull_request.pending_action = None;
            pull_request.current.pending_action = None;
            match pending {
                PendingAction::UpdateBranch { .. } => {
                    pull_request.branch_update_result = Some(branch_update_result.clone());
                    pull_request.current.branch_update_result = Some(branch_update_result.clone());
                }
                PendingAction::Merge { .. } => {
                    pull_request.own_merge = false;
                    pull_request.current.own_merge = false;
                    pull_request.merge_result = Some(merge_result.clone());
                    pull_request.current.merge_result = Some(merge_result.clone());
                }
            }
            changed = true;
        }
    }
    changed
}
