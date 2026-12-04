use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use passuff_config::CoreConfig;

use crate::action_api::{ActionError, PullRequestActions};
use crate::credential::CredentialSource;
use crate::domain::{
    MergeResult, MergeState, MergeStrategy, PendingAction, PullRequestKey, ReviewDecision,
    WatcherState,
};
use crate::github::GitHubWriteGateway;
use crate::state::SnapshotStore;

const POLL_INTERVAL: Duration = Duration::from_millis(250);
const MAX_POLLS: usize = 20;

/// Owns the merge request lifecycle behind `PullRequestActions`.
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

    async fn save_observation(
        &self,
        state: &mut WatcherState,
        owner: &str,
        key: &PullRequestKey,
        result: &MergeResult,
    ) -> Result<(), ActionError> {
        let key_string = key.to_string();
        let pull_request = state
            .accounts
            .get_mut(owner)
            .and_then(|account| account.pull_requests.get_mut(&key_string))
            .ok_or_else(|| ActionError::Message("watched pull request disappeared".to_string()))?;
        let pending = match result {
            MergeResult::Pending { .. } => pull_request.pending_action.clone(),
            _ => None,
        };
        let own_merge = matches!(
            result,
            MergeResult::Merged | MergeResult::Enqueued | MergeResult::Pending { .. }
        );
        pull_request.pending_action = pending.clone();
        pull_request.current.pending_action = pending;
        pull_request.merge_result = Some(result.clone());
        pull_request.current.merge_result = Some(result.clone());
        pull_request.own_merge = own_merge;
        pull_request.current.own_merge = own_merge;
        self.store.save(state).await?;
        Ok(())
    }

    async fn record_result(
        &self,
        state: &mut WatcherState,
        owner: &str,
        key: &PullRequestKey,
        result: MergeResult,
    ) -> Result<MergeResult, ActionError> {
        self.save_observation(state, owner, key, &result).await?;
        Ok(result)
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
        let mut state = self.store.load().await?;
        let key_string = key.to_string();
        let owner = state
            .accounts
            .iter()
            .find(|(label, account_state)| {
                label.as_str() == account && account_state.pull_requests.contains_key(&key_string)
            })
            .map(|(label, _)| label.clone())
            .or_else(|| {
                state
                    .accounts
                    .iter()
                    .find(|(_, account)| account.pull_requests.contains_key(&key_string))
                    .map(|(label, _)| label.clone())
            });
        let Some(owner) = owner else {
            return Ok(MergeResult::Refused {
                reason: "pull request is not watched".to_string(),
            });
        };
        let pull_request = &state.accounts[&owner].pull_requests[&key_string];
        if pull_request.current.state != crate::domain::PrState::Open {
            return Ok(MergeResult::Refused {
                reason: format!(
                    "pull request {}",
                    match pull_request.current.state {
                        crate::domain::PrState::Merged => "merged",
                        crate::domain::PrState::Closed => "closed",
                        crate::domain::PrState::Open => "open",
                    }
                ),
            });
        }
        if pull_request.review_decision != ReviewDecision::Approved {
            return Ok(MergeResult::Refused {
                reason: format!("review decision {}", pull_request.review_decision.label()),
            });
        }
        if pull_request.merge_state != MergeState::Clean {
            return Ok(MergeResult::Refused {
                reason: format!("merge state {}", pull_request.merge_state.label()),
            });
        }
        if !pull_request.allowed_merge_methods.allows(strategy) {
            return Ok(MergeResult::Refused {
                reason: "strategy not allowed".to_string(),
            });
        }
        if pull_request.pending_action.is_some() {
            return Ok(MergeResult::Refused {
                reason: "a merge is pending".to_string(),
            });
        }
        if pull_request.current.head_oid != confirmed_head {
            return Ok(MergeResult::Refused {
                reason: "head changed".to_string(),
            });
        }
        if !account_can_write(&state, account, &key.repository) {
            return Ok(MergeResult::Refused {
                reason: "no acting account".to_string(),
            });
        }
        let node_id = pull_request.node_id.clone();
        let stacked = pull_request.stack.is_some();
        let action = PendingAction::Merge {
            strategy,
            confirmed_head: confirmed_head.to_string(),
        };
        let entry = state
            .accounts
            .get_mut(&owner)
            .expect("owner account")
            .pull_requests
            .get_mut(&key_string)
            .expect("watched pull request");
        entry.pending_action = Some(action.clone());
        entry.current.pending_action = Some(action);
        entry.own_merge = true;
        entry.current.own_merge = true;
        self.store.save(&state).await?;

        let Some(account_config) = self.config.accounts.get(account) else {
            return self
                .record_result(
                    &mut state,
                    &owner,
                    key,
                    MergeResult::Failed {
                        reason: format!("account {account} is not configured"),
                    },
                )
                .await;
        };
        let token = match self.credentials.resolve(&account_config.credential).await {
            Ok(token) => token,
            Err(error) => {
                return self
                    .record_result(
                        &mut state,
                        &owner,
                        key,
                        MergeResult::Failed {
                            reason: error.to_string(),
                        },
                    )
                    .await;
            }
        };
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
            if polls >= MAX_POLLS {
                break;
            }
            tokio::time::sleep(POLL_INTERVAL).await;
            result = match self
                .gateway
                .poll_merge(&token, &account_config.graphql_url, key, uuid)
                .await
            {
                Ok(result) => result,
                Err(error) => MergeResult::Failed {
                    reason: error.to_string(),
                },
            };
            polls += 1;
        }
        self.record_result(&mut state, &owner, key, result).await
    }
}

fn account_can_write(state: &WatcherState, account: &str, repository: &str) -> bool {
    state.accounts.get(account).is_some_and(|account_state| {
        account_state.pull_requests.values().any(|pull_request| {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::AuthoredPullRequest;
    use crate::domain::{AccountState, CiResult, PrState, ReviewDecision, WatchedPullRequest};
    use async_trait::async_trait;
    use passuff_config::ConfigLoader;
    use std::sync::Mutex;

    struct MemoryStore(Mutex<WatcherState>);

    #[async_trait]
    impl SnapshotStore for MemoryStore {
        async fn load(&self) -> Result<WatcherState, crate::domain::StateError> {
            Ok(self.0.lock().unwrap().clone())
        }
        async fn save(&self, state: &WatcherState) -> Result<(), crate::domain::StateError> {
            *self.0.lock().unwrap() = state.clone();
            Ok(())
        }
    }

    struct RewritingCredentials;

    #[async_trait]
    impl CredentialSource for RewritingCredentials {
        async fn resolve(
            &self,
            _spec: &passuff_config::CredentialSpec,
        ) -> Result<String, crate::credential::CredentialError> {
            Ok("token".to_string())
        }
    }

    struct RecordingGateway(Mutex<MergeResult>);

    #[async_trait]
    impl GitHubWriteGateway for RecordingGateway {
        async fn merge(
            &self,
            _token: &str,
            _graphql_url: &url::Url,
            _key: &PullRequestKey,
            _node_id: &str,
            _strategy: MergeStrategy,
            _expected_head: &str,
            _stacked: bool,
        ) -> Result<MergeResult, crate::github::GitHubError> {
            Ok(self.0.lock().unwrap().clone())
        }

        async fn poll_merge(
            &self,
            _token: &str,
            _graphql_url: &url::Url,
            _key: &PullRequestKey,
            _uuid: &str,
        ) -> Result<MergeResult, crate::github::GitHubError> {
            Ok(MergeResult::Merged)
        }
    }

    fn config() -> CoreConfig {
        ConfigLoader::parse(
            "[accounts.personal]\ntoken_env = \"TOKEN\"\ngraphql_url = \"http://127.0.0.1/graphql\"\n",
        )
        .expect("config")
        .core
    }

    fn authored() -> AuthoredPullRequest {
        AuthoredPullRequest {
            key: PullRequestKey::new("acme/api", 42),
            node_id: "node-42".to_string(),
            author: "octo".to_string(),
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
            head_oid: "abc123".to_string(),
            ci: CiResult::default(),
            comments: Vec::new(),
            reviews: Vec::new(),
            review_comments: Vec::new(),
            review_decision: ReviewDecision::Approved,
            merge_state: MergeState::Clean,
            viewer_permission: "WRITE".to_string(),
            allowed_merge_methods: crate::domain::AllowedMergeMethods {
                squash: true,
                rebase: true,
            },
        }
    }

    fn service(gateway: MergeResult) -> ActionService {
        let watched =
            WatchedPullRequest::from_baseline(&authored(), "2026-11-02T10:00:00Z".to_string());
        let mut state = WatcherState {
            version: 3,
            ..WatcherState::default()
        };
        state.accounts.insert(
            "personal".to_string(),
            AccountState {
                login: "octo".to_string(),
                last_check_at: None,
                pull_requests: [("acme/api#42".to_string(), watched)].into(),
            },
        );
        ActionService::new(
            config(),
            Arc::new(MemoryStore(Mutex::new(state))),
            Arc::new(RecordingGateway(Mutex::new(gateway))),
            Arc::new(RewritingCredentials),
        )
    }

    #[tokio::test]
    async fn a_changed_head_is_refused_before_the_request() {
        let service = service(MergeResult::Merged);
        let result = service
            .merge(
                "personal",
                &PullRequestKey::new("acme/api", 42),
                MergeStrategy::Squash,
                "other",
            )
            .await
            .expect("merge");
        assert_eq!(
            result,
            MergeResult::Refused {
                reason: "head changed".to_string()
            }
        );
    }

    #[tokio::test]
    async fn a_merge_records_the_result_and_pending_action() {
        let service = service(MergeResult::Merged);
        let result = service
            .merge(
                "personal",
                &PullRequestKey::new("acme/api", 42),
                MergeStrategy::Squash,
                "abc123",
            )
            .await
            .expect("merge");
        assert_eq!(result, MergeResult::Merged);
        let state = service.store.load().await.expect("state");
        let pull_request = &state.accounts["personal"].pull_requests["acme/api#42"];
        assert!(pull_request.pending_action.is_none());
        assert_eq!(pull_request.merge_result, Some(MergeResult::Merged));
        assert!(pull_request.own_merge);
    }
}
