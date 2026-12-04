use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use passuff_config::CoreConfig;

use crate::action_api::{ActionError, PullRequestActions};
use crate::credential::CredentialSource;
use crate::domain::{
    MergeResult, MergeState, MergeStrategy, PendingAction, PrState, PullRequestKey, ReviewDecision,
    WatchedPullRequest,
};
use crate::github::GitHubWriteGateway;
use crate::state::SnapshotStore;

/// How many times a pending asynchronous merge is polled before the result is
/// reported as still pending.
const MERGE_POLL_ATTEMPTS: usize = 30;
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
        let pull_request = pull_request_mut(&mut state, account, key)?;

        if let Some(reason) = merge_blocker(pull_request, strategy, confirmed_head) {
            return Ok(MergeResult::Refused { reason });
        }

        let token = self
            .credentials
            .resolve(&account_config.credential)
            .await
            .map_err(|error| ActionError::Message(error.to_string()))?;

        let pending = PendingAction::Merge {
            strategy,
            confirmed_head: confirmed_head.to_string(),
        };
        let stacked = pull_request.stack.is_some();
        let node_id = pull_request.node_id.clone();
        pull_request.pending_action = Some(pending.clone());
        pull_request.current.pending_action = Some(pending);
        pull_request.merge_result = None;
        pull_request.current.merge_result = None;
        pull_request.own_merge = true;
        pull_request.current.own_merge = true;
        self.store.save(&state).await?;

        let mut result = self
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
            .map_err(|error| ActionError::Message(error.to_string()))?;

        let mut polls = 0;
        while let MergeResult::Pending { uuid } = &result {
            if polls >= MERGE_POLL_ATTEMPTS {
                break;
            }
            let uuid = uuid.clone();
            tokio::time::sleep(MERGE_POLL_INTERVAL).await;
            result = self
                .gateway
                .poll_merge(&token, &account_config.graphql_url, key, &uuid)
                .await
                .map_err(|error| ActionError::Message(error.to_string()))?;
            polls += 1;
        }

        let mut state = self.store.load().await?;
        if let Some(pull_request) = state
            .accounts
            .get_mut(account)
            .and_then(|entry| entry.pull_requests.get_mut(&key.to_string()))
        {
            record_result(pull_request, &result);
            self.store.save(&state).await?;
        }
        Ok(result)
    }
}

fn pull_request_mut<'a>(
    state: &'a mut crate::domain::WatcherState,
    account: &str,
    key: &PullRequestKey,
) -> Result<&'a mut WatchedPullRequest, ActionError> {
    state
        .accounts
        .get_mut(account)
        .and_then(|entry| entry.pull_requests.get_mut(&key.to_string()))
        .ok_or_else(|| ActionError::Message(format!("{key} is not watched by {account}")))
}

/// The reason a confirmed merge must not reach GitHub, or `None` when it may.
fn merge_blocker(
    pull_request: &WatchedPullRequest,
    strategy: MergeStrategy,
    confirmed_head: &str,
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
    if !can_write(&pull_request.current.viewer_permission) {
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

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, VecDeque};
    use std::sync::Mutex;

    use async_trait::async_trait;
    use passuff_config::{AccountConfig, CredentialSpec, EventToggles, FocusConfig, WatchConfig};
    use url::Url;

    use super::*;
    use crate::credential::CredentialError;
    use crate::domain::{
        AccountState, AllowedMergeMethods, AuthoredPullRequest, CiResult, PullRequestStack,
        StateError, WatcherState,
    };
    use crate::github::GitHubError;

    fn pull_request(head: &str) -> AuthoredPullRequest {
        AuthoredPullRequest {
            key: PullRequestKey::new("acme/api", 42),
            node_id: "node-42".to_string(),
            author: "octo-personal".to_string(),
            title: "Pull request".to_string(),
            body: String::new(),
            url: "https://github.com/acme/api/pull/42".to_string(),
            created_at: "2026-11-02T09:00:00Z".to_string(),
            updated_at: "2026-11-02T09:00:00Z".to_string(),
            merged_at: None,
            closed_at: None,
            state: PrState::Open,
            merged: false,
            is_draft: false,
            assignees: Vec::new(),
            labels: Vec::new(),
            milestone: None,
            base_ref: "main".to_string(),
            merged_by: None,
            stack: None,
            head_oid: head.to_string(),
            ci: CiResult::default(),
            comments: Vec::new(),
            reviews: Vec::new(),
            review_comments: Vec::new(),
            review_decision: ReviewDecision::Approved,
            merge_state: MergeState::Clean,
            viewer_permission: "WRITE".to_string(),
            allowed_merge_methods: AllowedMergeMethods {
                squash: true,
                rebase: true,
            },
        }
    }

    fn watched(head: &str) -> WatchedPullRequest {
        WatchedPullRequest::from_baseline(&pull_request(head), "2026-11-02T09:00:00Z".to_string())
    }

    fn state_with(pull_request: WatchedPullRequest) -> WatcherState {
        let mut account = AccountState {
            login: "octo-personal".to_string(),
            last_check_at: None,
            pull_requests: BTreeMap::new(),
        };
        account
            .pull_requests
            .insert("acme/api#42".to_string(), pull_request);
        let mut accounts = BTreeMap::new();
        accounts.insert("personal".to_string(), account);
        WatcherState {
            version: 3,
            accounts,
            activity: Vec::new(),
            next_activity_id: 0,
            last_scope: None,
        }
    }

    fn config() -> CoreConfig {
        let mut accounts = BTreeMap::new();
        accounts.insert(
            "personal".to_string(),
            AccountConfig {
                credential: CredentialSpec::Env {
                    variable: "PASSUFF_TEST_TOKEN".to_string(),
                },
                graphql_url: Url::parse("http://127.0.0.1/graphql").expect("url"),
                expected_login: None,
            },
        );
        CoreConfig {
            accounts,
            events: EventToggles::default(),
            watch: WatchConfig::default(),
            focus: FocusConfig::default(),
        }
    }

    #[derive(Clone)]
    struct MemoryStore(Arc<Mutex<WatcherState>>);

    impl MemoryStore {
        fn new(state: WatcherState) -> Self {
            Self(Arc::new(Mutex::new(state)))
        }

        fn snapshot(&self) -> WatcherState {
            self.0.lock().expect("state").clone()
        }
    }

    #[async_trait]
    impl SnapshotStore for MemoryStore {
        async fn load(&self) -> Result<WatcherState, StateError> {
            Ok(self.snapshot())
        }

        async fn save(&self, state: &WatcherState) -> Result<(), StateError> {
            *self.0.lock().expect("state") = state.clone();
            Ok(())
        }
    }

    struct Token;

    #[async_trait]
    impl CredentialSource for Token {
        async fn resolve(&self, _spec: &CredentialSpec) -> Result<String, CredentialError> {
            Ok("token".to_string())
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct MergeCall {
        key: PullRequestKey,
        strategy: MergeStrategy,
        expected_head: String,
        stacked: bool,
    }

    #[derive(Default)]
    struct FakeGateway {
        results: Mutex<VecDeque<MergeResult>>,
        calls: Mutex<Vec<MergeCall>>,
    }

    impl FakeGateway {
        fn with_results(results: Vec<MergeResult>) -> Arc<Self> {
            Arc::new(Self {
                results: Mutex::new(results.into()),
                calls: Mutex::new(Vec::new()),
            })
        }

        fn calls(&self) -> Vec<MergeCall> {
            self.calls.lock().expect("calls").clone()
        }

        fn next_result(&self) -> MergeResult {
            self.results
                .lock()
                .expect("results")
                .pop_front()
                .unwrap_or(MergeResult::Merged)
        }
    }

    #[async_trait]
    impl GitHubWriteGateway for FakeGateway {
        async fn merge(
            &self,
            _token: &str,
            _graphql_url: &Url,
            key: &PullRequestKey,
            _node_id: &str,
            strategy: MergeStrategy,
            expected_head: &str,
            stacked: bool,
        ) -> Result<MergeResult, GitHubError> {
            self.calls.lock().expect("calls").push(MergeCall {
                key: key.clone(),
                strategy,
                expected_head: expected_head.to_string(),
                stacked,
            });
            Ok(self.next_result())
        }

        async fn poll_merge(
            &self,
            _token: &str,
            _graphql_url: &Url,
            _key: &PullRequestKey,
            _uuid: &str,
        ) -> Result<MergeResult, GitHubError> {
            Ok(self.next_result())
        }
    }

    fn service(
        state: WatcherState,
        gateway: Arc<FakeGateway>,
    ) -> (ActionService, MemoryStore, Arc<FakeGateway>) {
        let store = MemoryStore::new(state);
        let service = ActionService::new(
            config(),
            Arc::new(store.clone()),
            gateway.clone(),
            Arc::new(Token),
        );
        (service, store, gateway)
    }

    fn key() -> PullRequestKey {
        PullRequestKey::new("acme/api", 42)
    }

    async fn merge(
        service: &ActionService,
        strategy: MergeStrategy,
        confirmed_head: &str,
    ) -> MergeResult {
        service
            .merge("personal", &key(), strategy, confirmed_head)
            .await
            .expect("merge result")
    }

    #[tokio::test]
    async fn a_changed_head_is_refused_before_the_request() {
        let (service, store, gateway) = service(
            state_with(watched("9d8e7f")),
            FakeGateway::with_results(vec![]),
        );
        let result = merge(&service, MergeStrategy::Squash, "1a2b3c").await;
        assert_eq!(
            result,
            MergeResult::Refused {
                reason: "head changed".to_string()
            }
        );
        assert!(gateway.calls().is_empty());
        assert!(
            store.snapshot().accounts["personal"].pull_requests["acme/api#42"]
                .pending_action
                .is_none()
        );
    }

    #[tokio::test]
    async fn a_pending_action_blocks_another_merge() {
        let mut pull_request = watched("1a2b3c");
        pull_request.pending_action = Some(PendingAction::Merge {
            strategy: MergeStrategy::Squash,
            confirmed_head: "1a2b3c".to_string(),
        });
        let (service, store, gateway) =
            service(state_with(pull_request), FakeGateway::with_results(vec![]));
        let result = merge(&service, MergeStrategy::Squash, "1a2b3c").await;
        assert_eq!(
            result,
            MergeResult::Refused {
                reason: "a merge is pending".to_string()
            }
        );
        assert!(gateway.calls().is_empty());
        assert!(
            store.snapshot().accounts["personal"].pull_requests["acme/api#42"]
                .pending_action
                .is_some()
        );
    }

    #[tokio::test]
    async fn a_merged_result_is_recorded_and_clears_the_pending_action() {
        let (service, store, gateway) = service(
            state_with(watched("1a2b3c")),
            FakeGateway::with_results(vec![MergeResult::Merged]),
        );
        let result = merge(&service, MergeStrategy::Rebase, "1a2b3c").await;
        assert_eq!(result, MergeResult::Merged);
        assert_eq!(
            gateway.calls(),
            vec![MergeCall {
                key: key(),
                strategy: MergeStrategy::Rebase,
                expected_head: "1a2b3c".to_string(),
                stacked: false,
            }]
        );
        let state = store.snapshot();
        let pull_request = &state.accounts["personal"].pull_requests["acme/api#42"];
        assert_eq!(pull_request.merge_result, Some(MergeResult::Merged));
        assert!(pull_request.pending_action.is_none());
        assert!(pull_request.own_merge);
    }

    #[tokio::test]
    async fn a_pending_result_is_polled_to_a_final_result() {
        let (service, store, _gateway) = service(
            state_with(watched("1a2b3c")),
            FakeGateway::with_results(vec![
                MergeResult::Pending {
                    uuid: "merge-uuid-1".to_string(),
                },
                MergeResult::Merged,
            ]),
        );
        let result = merge(&service, MergeStrategy::Squash, "1a2b3c").await;
        assert_eq!(result, MergeResult::Merged);
        let state = store.snapshot();
        let pull_request = &state.accounts["personal"].pull_requests["acme/api#42"];
        assert_eq!(pull_request.merge_result, Some(MergeResult::Merged));
        assert!(pull_request.pending_action.is_none());
    }

    #[tokio::test]
    async fn a_stacked_pull_request_uses_the_async_merge_endpoint() {
        let mut pull_request = watched("1a2b3c");
        pull_request.stack = Some(PullRequestStack {
            number: 7,
            size: 2,
            position: 2,
            base: "main".to_string(),
        });
        let (service, _store, gateway) = service(
            state_with(pull_request),
            FakeGateway::with_results(vec![MergeResult::Enqueued]),
        );
        let result = merge(&service, MergeStrategy::Squash, "1a2b3c").await;
        assert_eq!(result, MergeResult::Enqueued);
        assert!(gateway.calls()[0].stacked);
    }

    #[tokio::test]
    async fn a_failed_result_clears_the_pending_action_and_the_own_merge_marker() {
        let (service, store, _gateway) = service(
            state_with(watched("1a2b3c")),
            FakeGateway::with_results(vec![MergeResult::Failed {
                reason: "branch protection".to_string(),
            }]),
        );
        let result = merge(&service, MergeStrategy::Squash, "1a2b3c").await;
        assert_eq!(
            result,
            MergeResult::Failed {
                reason: "branch protection".to_string()
            }
        );
        let state = store.snapshot();
        let pull_request = &state.accounts["personal"].pull_requests["acme/api#42"];
        assert!(pull_request.pending_action.is_none());
        assert!(!pull_request.own_merge);
    }
}
