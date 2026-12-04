//! The pull request action service: rechecks a confirmed merge against the
//! stored observations, records the pending action, performs the request through
//! the acting account, and records the final result.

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

/// The failed reason reported when an asynchronous merge never settles.
const MERGE_RESULT_UNAVAILABLE: &str = "merge result unavailable";

/// How many times an asynchronous merge result is polled.
const MERGE_POLL_ATTEMPTS: u32 = 5;

/// The interval between asynchronous merge result polls.
const MERGE_POLL_INTERVAL: Duration = Duration::from_secs(1);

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

    /// Report every pending action left by a previous run as unavailable.
    ///
    /// The merge result cannot be read back once the process that requested it
    /// is gone, so the action is settled with the failed result and both the
    /// pending action and the own-merge marker clear; the next observation
    /// reconciles the pull request.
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
                pull_request.pending_action = None;
                pull_request.current.pending_action = None;
                pull_request.own_merge = false;
                pull_request.current.own_merge = false;
                let unavailable = failed(MERGE_RESULT_UNAVAILABLE.to_string());
                pull_request.merge_result = Some(unavailable.clone());
                pull_request.current.merge_result = Some(unavailable);
                changed = true;
            }
        }
        if changed {
            self.store.save(&state).await?;
        }
        Ok(())
    }

    async fn poll_result(
        &self,
        token: &str,
        graphql_url: &Url,
        key: &PullRequestKey,
        uuid: &str,
    ) -> MergeResult {
        let mut uuid = uuid.to_string();
        for attempt in 1..=MERGE_POLL_ATTEMPTS {
            if attempt > 1 {
                tokio::time::sleep(MERGE_POLL_INTERVAL).await;
            }
            match self
                .gateway
                .poll_merge(token, graphql_url, key, &uuid)
                .await
            {
                Ok(MergeResult::Pending { uuid: next }) => uuid = next,
                Ok(result) => return result,
                Err(error) => return failed(failure_reason(&error)),
            }
        }
        failed(MERGE_RESULT_UNAVAILABLE.to_string())
    }

    /// Clear the pending action, settle the own-merge marker, and record the
    /// final result on every account that watches the pull request.
    async fn finish(
        &self,
        mut state: WatcherState,
        key: &str,
        result: MergeResult,
    ) -> Result<MergeResult, ActionError> {
        for account in state.accounts.values_mut() {
            if let Some(watched) = account.pull_requests.get_mut(key) {
                watched.pending_action = None;
                watched.current.pending_action = None;
                if !matches!(result, MergeResult::Merged | MergeResult::Enqueued) {
                    watched.own_merge = false;
                    watched.current.own_merge = false;
                }
                watched.merge_result = Some(result.clone());
                watched.current.merge_result = Some(result.clone());
            }
        }
        self.store.save(&state).await?;
        Ok(result)
    }
}

#[async_trait]
impl PullRequestActions for ActionService {
    async fn merge(&self, request: &MergeRequest) -> Result<MergeResult, ActionError> {
        let mut state = self.store.load().await?;
        let key = request.key.to_string();
        let (node_id, stack) = {
            let Some(watched) = watched(&state, request, &key) else {
                return Ok(refused("not watched"));
            };
            if let Some(reason) = gate(&state, watched, request) {
                return Ok(refused(reason));
            }
            (watched.node_id.clone(), watched.stack.clone())
        };
        let Some(acting) = self.config.accounts.get(&request.acting_account) else {
            return Ok(refused("no acting account"));
        };

        record_pending(&mut state, &key, request);
        self.store.save(&state).await?;

        let token = match self.credentials.resolve(&acting.credential).await {
            Ok(token) => token,
            Err(error) => {
                let result = failed(error.to_string());
                return self.finish(state, &key, result).await;
            }
        };

        // A pull request GitHub reports as a stack member merges through the
        // asynchronous endpoint so GitHub applies the stack rule; a standalone
        // pull request merges through the synchronous mutation.
        let stacked = stack.is_some();
        let mut result = match self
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
            Err(error) => failed(failure_reason(&error)),
        };
        if let MergeResult::Pending { uuid } = &result {
            result = self
                .poll_result(&token, &acting.graphql_url, &request.key, uuid)
                .await;
        }
        self.finish(state, &key, result).await
    }
}

fn watched<'a>(
    state: &'a WatcherState,
    request: &MergeRequest,
    key: &str,
) -> Option<&'a WatchedPullRequest> {
    state
        .accounts
        .get(&request.watching_account)
        .and_then(|account| account.pull_requests.get(key))
}

/// The reason the confirmed merge cannot proceed, checked against the watching
/// account's observation and the acting account's write permission.
fn gate(
    state: &WatcherState,
    pull_request: &WatchedPullRequest,
    request: &MergeRequest,
) -> Option<String> {
    if pull_request.current.state != PrState::Open {
        return Some(format!(
            "pull request {}",
            state_label(&pull_request.current.state)
        ));
    }
    if pull_request.pending_action.is_some() || pull_request.current.pending_action.is_some() {
        return Some("a merge is pending".to_string());
    }
    let current = &pull_request.current;
    if current.review_decision != ReviewDecision::Approved {
        return Some(format!(
            "review decision {}",
            current.review_decision.label()
        ));
    }
    if current.merge_state != MergeState::Clean {
        return Some(format!("merge state {}", current.merge_state.label()));
    }
    if !current.allowed_merge_methods.allows(request.strategy) {
        return Some("no allowed strategy".to_string());
    }
    if current.head_oid != request.confirmed_head {
        return Some("head changed".to_string());
    }
    if !can_write(state, &request.acting_account, &request.key.repository) {
        return Some("no acting account".to_string());
    }
    None
}

fn record_pending(state: &mut WatcherState, key: &str, request: &MergeRequest) {
    let action = PendingAction::Merge {
        strategy: request.strategy,
        confirmed_head: request.confirmed_head.clone(),
    };
    for account in state.accounts.values_mut() {
        if let Some(watched) = account.pull_requests.get_mut(key) {
            watched.pending_action = Some(action.clone());
            watched.current.pending_action = Some(action.clone());
            watched.own_merge = true;
            watched.current.own_merge = true;
            watched.merge_result = None;
            watched.current.merge_result = None;
        }
    }
}

/// Whether the account's observations report write permission on the
/// repository.
fn can_write(state: &WatcherState, account: &str, repository: &str) -> bool {
    state.accounts.get(account).is_some_and(|observations| {
        observations.pull_requests.values().any(|pull_request| {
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

fn state_label(state: &PrState) -> &'static str {
    match state {
        PrState::Open => "open",
        PrState::Merged => "merged",
        PrState::Closed => "closed",
    }
}

fn refused(reason: impl Into<String>) -> MergeResult {
    MergeResult::Refused {
        reason: reason.into(),
    }
}

fn failed(reason: String) -> MergeResult {
    MergeResult::Failed { reason }
}

/// The reason a GitHub failure is reported with.
fn failure_reason(error: &GitHubError) -> String {
    match error {
        GitHubError::Transport(message)
        | GitHubError::Malformed(message)
        | GitHubError::GraphQl(message) => message.clone(),
        other => other.to_string(),
    }
}
