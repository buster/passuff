use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use async_trait::async_trait;
use chrono::DateTime;
use passuff_config::{CoreConfig, Involvement};

use crate::domain::{
    ActivityRecord, BranchUpdateResult, CiState, CoreError, MergeResult, MergeState, MergeStrategy,
    PendingAction, PrState, PullRequestKey, PullRequestStack, ReviewDecision, WatchedPullRequest,
    WatcherState,
};
use crate::state::SnapshotStore;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountView {
    pub label: String,
    pub login: Option<String>,
    pub last_check_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullRequestView {
    pub key: PullRequestKey,
    pub account: String,
    pub state: PrState,
    pub ci_state: CiState,
    pub title: String,
    pub url: String,
    pub author: String,
    pub created_at: String,
    pub description: String,
    pub assignees: Vec<String>,
    pub is_draft: bool,
    pub updated_at: String,
    pub head_oid: String,
    pub stack: Option<PullRequestStack>,
    pub ignored: bool,
    pub involvements: Vec<Involvement>,
    pub review_decision: ReviewDecision,
    pub merge_state: MergeState,
    pub allowed_strategies: Vec<MergeStrategy>,
    pub acting_accounts: Vec<String>,
    pub default_acting_account: Option<String>,
    pub pending_action: Option<PendingAction>,
    pub merge_result: Option<MergeResult>,
    pub branch_update_result: Option<BranchUpdateResult>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InboxView {
    pub accounts: Vec<AccountView>,
    pub scope: Vec<String>,
    pub scope_label: String,
    pub pull_requests: Vec<PullRequestView>,
    pub activity: Vec<ActivityRecord>,
    pub unread: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadOutcome {
    pub found: bool,
    pub changed: usize,
    pub unread: usize,
}

#[async_trait]
pub trait InboxService: Send + Sync {
    async fn view(&self, config: &CoreConfig) -> Result<InboxView, CoreError>;
    async fn mark_read(&self, id: &str) -> Result<ReadOutcome, CoreError>;
    async fn mark_all_read(&self) -> Result<ReadOutcome, CoreError>;
}

/// When the activity happened, falling back to the fetch time when GitHub
/// reported no occurrence time.
pub fn effective_time(record: &ActivityRecord) -> &str {
    record.occurred_at.as_deref().unwrap_or(&record.observed_at)
}

/// True when the record has no reported occurrence time and shows the fetch
/// time instead.
pub fn is_approximate(record: &ActivityRecord) -> bool {
    record.occurred_at.is_none()
}

/// The stored relations, plus `authored` when the state predates relations and
/// the account login names the author. An unknown relation is still derivable.
fn recorded_involvements(pr: &WatchedPullRequest, login: &str) -> Vec<Involvement> {
    let mut involvements = pr.involvements.clone();
    if involvements.is_empty() && !login.is_empty() && pr.author.eq_ignore_ascii_case(login) {
        involvements.push(Involvement::Authored);
    }
    involvements
}

fn is_writer(permission: &str) -> bool {
    matches!(
        permission.to_ascii_uppercase().as_str(),
        "WRITE" | "MAINTAIN" | "ADMIN"
    )
}

fn record_time(record: &ActivityRecord) -> Option<DateTime<chrono::FixedOffset>> {
    DateTime::parse_from_rfc3339(effective_time(record))
        .ok()
        .or_else(|| DateTime::parse_from_rfc3339(&record.observed_at).ok())
}

pub struct Inbox {
    store: Arc<dyn SnapshotStore>,
}

impl Inbox {
    pub fn new(store: Arc<dyn SnapshotStore>) -> Self {
        Self { store }
    }

    fn view_from_state(config: &CoreConfig, state: &WatcherState) -> InboxView {
        let accounts = config
            .accounts
            .keys()
            .map(|label| {
                let account = state.accounts.get(label);
                AccountView {
                    label: label.clone(),
                    login: account.map(|account| account.login.clone()),
                    last_check_at: account.and_then(|account| account.last_check_at.clone()),
                }
            })
            .collect();
        let mut writers: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (label, account) in &state.accounts {
            if !config.accounts.contains_key(label) {
                continue;
            }
            for pull_request in account.pull_requests.values() {
                if is_writer(&pull_request.current.viewer_permission) {
                    writers
                        .entry(pull_request.repository.to_ascii_lowercase())
                        .or_default()
                        .insert(label.clone());
                }
            }
        }
        let mut pull_requests: Vec<PullRequestView> = state
            .accounts
            .iter()
            .flat_map(|(label, account)| {
                account
                    .pull_requests
                    .values()
                    .map(move |pr| (pr, label.as_str(), account.login.as_str()))
            })
            .map(|(pr, label, login)| {
                let involvements = recorded_involvements(pr, login);
                let acting_accounts: Vec<String> = writers
                    .get(&pr.repository.to_ascii_lowercase())
                    .map(|labels| labels.iter().cloned().collect())
                    .unwrap_or_default();
                let default_acting_account = acting_accounts
                    .iter()
                    .find(|acting| acting.as_str() == label)
                    .cloned()
                    .or_else(|| acting_accounts.first().cloned());
                PullRequestView {
                    key: PullRequestKey::new(pr.repository.clone(), pr.number),
                    account: label.to_string(),
                    state: pr.current.state.clone(),
                    ci_state: pr.current.ci_state.clone(),
                    title: pr.title.clone(),
                    url: pr.url.clone(),
                    author: pr.author.clone(),
                    created_at: pr.created_at.clone(),
                    description: pr.description.clone(),
                    assignees: pr.assignees.clone(),
                    is_draft: pr.is_draft,
                    updated_at: pr.updated_at.clone(),
                    head_oid: pr.current.head_oid.clone(),
                    stack: pr.stack.clone(),
                    ignored: config.watch.ignores(&pr.repository, pr.number),
                    involvements,
                    review_decision: pr.review_decision,
                    merge_state: pr.merge_state,
                    allowed_strategies: pr.allowed_merge_methods.strategies(),
                    acting_accounts,
                    default_acting_account,
                    pending_action: pr.pending_action.clone(),
                    merge_result: pr.merge_result.clone(),
                    branch_update_result: pr.branch_update_result.clone(),
                }
            })
            .collect();
        pull_requests.retain(|pr| config.watch.allows_repository(&pr.key.repository));
        let involvements: std::collections::BTreeMap<String, Vec<Involvement>> = pull_requests
            .iter()
            .map(|pr| (pr.key.to_string(), pr.involvements.clone()))
            .collect();
        pull_requests.retain(|pr| config.focus.includes(&pr.involvements));
        pull_requests.sort_by(|a, b| a.key.cmp(&b.key));
        let mut activity: Vec<(usize, ActivityRecord)> = state
            .activity
            .iter()
            .enumerate()
            .filter(|(_, record)| {
                config.watch.allows_repository(&record.key.repository)
                    && !config
                        .watch
                        .ignores(&record.key.repository, record.key.number)
                    && involvements
                        .get(&record.key.to_string())
                        .is_none_or(|relations| config.focus.includes(relations))
            })
            .map(|(index, record)| (index, record.clone()))
            .collect();
        activity.sort_by(|(left_index, left), (right_index, right)| {
            record_time(right)
                .cmp(&record_time(left))
                .then_with(|| right.observed_at.cmp(&left.observed_at))
                .then_with(|| right_index.cmp(left_index))
        });
        let activity: Vec<ActivityRecord> =
            activity.into_iter().map(|(_, record)| record).collect();
        let unread = activity.iter().filter(|record| !record.read).count();
        InboxView {
            accounts,
            scope: config.watch.repositories.clone(),
            scope_label: config.watch.label(),
            pull_requests,
            activity,
            unread,
        }
    }
}

#[async_trait]
impl InboxService for Inbox {
    async fn view(&self, config: &CoreConfig) -> Result<InboxView, CoreError> {
        let state = self.store.load().await?;
        Ok(Self::view_from_state(config, &state))
    }

    async fn mark_read(&self, id: &str) -> Result<ReadOutcome, CoreError> {
        let mut state = self.store.load().await?;
        let unread = state.activity.iter().filter(|record| !record.read).count();
        let Some(record) = state.activity.iter_mut().find(|record| record.id == id) else {
            return Ok(ReadOutcome {
                found: false,
                changed: 0,
                unread,
            });
        };
        if record.read {
            return Ok(ReadOutcome {
                found: true,
                changed: 0,
                unread,
            });
        }
        record.read = true;
        let unread = unread - 1;
        self.store.save(&state).await?;
        Ok(ReadOutcome {
            found: true,
            changed: 1,
            unread,
        })
    }

    async fn mark_all_read(&self) -> Result<ReadOutcome, CoreError> {
        let mut state = self.store.load().await?;
        let mut changed = 0;
        for record in &mut state.activity {
            if !record.read {
                record.read = true;
                changed += 1;
            }
        }
        if changed > 0 {
            self.store.save(&state).await?;
        }
        Ok(ReadOutcome {
            found: true,
            changed,
            unread: 0,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{AccountState, ActivityEvent, PrState, WatchedPullRequest, WatcherState};
    use crate::domain::{AuthoredPullRequest, CiResult, CiState, Comment};
    use crate::state::JsonStateStore;
    use passuff_config::{AccountConfig, CredentialSpec, EventToggles, WatchConfig};

    use std::collections::BTreeMap;
    use std::sync::Arc;
    use url::Url;

    fn config() -> CoreConfig {
        CoreConfig {
            accounts: BTreeMap::from([(
                "personal".to_string(),
                AccountConfig {
                    credential: CredentialSpec::Env {
                        variable: "TOKEN".to_string(),
                    },
                    graphql_url: Url::parse("http://127.0.0.1/graphql").unwrap(),
                    expected_login: None,
                },
            )]),
            events: EventToggles::default(),
            watch: WatchConfig::default(),
            focus: passuff_config::FocusConfig::default(),
        }
    }

    fn authored() -> AuthoredPullRequest {
        AuthoredPullRequest {
            key: PullRequestKey::new("acme/api".to_string(), 42),
            node_id: "node-42".to_string(),
            author: "octo".to_string(),
            title: "Pull request acme/api#42".to_string(),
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
            ci: CiResult {
                state: CiState::Success,
                failed_checks: Vec::new(),
            },
            comments: Vec::<Comment>::new(),
            reviews: Vec::new(),
            review_comments: Vec::new(),
            review_decision: crate::domain::ReviewDecision::default(),
            merge_state: crate::domain::MergeState::default(),
            viewer_permission: String::new(),
            allowed_merge_methods: crate::domain::AllowedMergeMethods::default(),
        }
    }

    fn state() -> WatcherState {
        let watched = WatchedPullRequest::from_baseline(&authored(), "checked".to_string());
        let mut state = WatcherState {
            version: 2,
            accounts: BTreeMap::new(),
            activity: vec![
                ActivityRecord {
                    id: "a1".to_string(),
                    key: authored().key,
                    observed_at: "2026-11-02T10:00:00Z".to_string(),
                    occurred_at: None,
                    event: ActivityEvent::Comment {
                        author: "alice".to_string(),
                        body: "hi".to_string(),
                    },
                    read: false,
                },
                ActivityRecord {
                    id: "a2".to_string(),
                    key: authored().key,
                    observed_at: "2026-11-02T10:01:00Z".to_string(),
                    occurred_at: None,
                    event: ActivityEvent::CiRecovery,
                    read: true,
                },
            ],
            next_activity_id: 2,
            last_scope: None,
        };
        state.accounts.insert(
            "personal".to_string(),
            AccountState {
                login: "octo-personal".to_string(),
                last_check_at: Some("2026-11-02T10:00:00Z".to_string()),
                pull_requests: [("acme/api#42".to_string(), watched)].into(),
            },
        );
        state
    }

    fn store(path: &std::path::Path) -> Arc<dyn SnapshotStore> {
        std::fs::write(path, serde_json::to_string(&state()).unwrap()).unwrap();
        Arc::new(JsonStateStore::new(path))
    }

    #[tokio::test]
    async fn view_merges_accounts_and_orders_activity() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.json");
        let inbox = Inbox::new(store(&path));
        let view = inbox.view(&config()).await.unwrap();
        assert_eq!(view.accounts[0].login.as_deref(), Some("octo-personal"));
        assert_eq!(view.activity[0].id, "a2");
        assert_eq!(view.activity[1].id, "a1");
        assert_eq!(view.unread, 1);
        assert_eq!(view.pull_requests[0].key.to_string(), "acme/api#42");
        assert_eq!(view.pull_requests[0].title, "Pull request acme/api#42");
    }

    #[tokio::test]
    async fn mark_read_is_per_event_and_persists() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.json");
        let inbox = Inbox::new(store(&path));
        let outcome = inbox.mark_read("a1").await.unwrap();
        assert!(outcome.found);
        assert_eq!(outcome.changed, 1);
        assert_eq!(outcome.unread, 0);
        let view = inbox.view(&config()).await.unwrap();
        assert_eq!(view.unread, 0);
        assert_eq!(view.activity.len(), 2);

        let unknown = inbox.mark_read("a999").await.unwrap();
        assert!(!unknown.found);
        assert_eq!(unknown.changed, 0);
    }

    #[tokio::test]
    async fn missing_state_is_empty_and_mark_all_does_not_create_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.json");
        let inbox = Inbox::new(Arc::new(JsonStateStore::new(&path)));
        let view = inbox.view(&config()).await.unwrap();
        assert!(view.activity.is_empty());
        assert_eq!(view.unread, 0);
        let outcome = inbox.mark_all_read().await.unwrap();
        assert_eq!(outcome.changed, 0);
        assert!(!path.exists());
    }
    #[tokio::test]
    async fn ignored_pull_requests_stay_visible_without_their_activity() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.json");
        let inbox = Inbox::new(store(&path));
        let mut config = config();
        config.watch.ignored_pull_requests = vec!["acme/api#42".to_string()];
        let view = inbox.view(&config).await.unwrap();
        assert_eq!(view.pull_requests.len(), 1);
        assert!(view.pull_requests[0].ignored);
        assert!(view.activity.is_empty());
        assert_eq!(view.unread, 0);
    }

    #[tokio::test]
    async fn view_hides_out_of_focus_records_and_counts_visible_unread() {
        let dir = tempfile::tempdir().unwrap();
        let store = JsonStateStore::new(dir.path().join("state.json"));
        let mut state = WatcherState {
            version: 2,
            ..WatcherState::default()
        };
        let mut account = crate::domain::AccountState {
            login: "octo".to_string(),
            last_check_at: None,
            pull_requests: Default::default(),
        };
        let mut authored_pr =
            WatchedPullRequest::from_baseline(&authored(), "2026-11-02T10:00:00Z".to_string());
        authored_pr.involvements = vec![passuff_config::Involvement::Authored];
        let mut team_pr =
            WatchedPullRequest::from_baseline(&authored(), "2026-11-02T10:00:00Z".to_string());
        team_pr.repository = "acme/web".to_string();
        team_pr.number = 7;
        team_pr.involvements = vec![passuff_config::Involvement::TeamReviewRequested];
        account
            .pull_requests
            .insert("acme/api#42".to_string(), authored_pr);
        account
            .pull_requests
            .insert("acme/web#7".to_string(), team_pr);
        state.accounts.insert("personal".to_string(), account);
        state.activity = vec![
            ActivityRecord {
                id: "a1".to_string(),
                key: PullRequestKey::new("acme/api".to_string(), 42),
                observed_at: "2026-11-02T10:00:00Z".to_string(),
                occurred_at: None,
                event: ActivityEvent::Comment {
                    author: "alice".to_string(),
                    body: "hi".to_string(),
                },
                read: false,
            },
            ActivityRecord {
                id: "a2".to_string(),
                key: PullRequestKey::new("acme/web".to_string(), 7),
                observed_at: "2026-11-02T10:00:00Z".to_string(),
                occurred_at: None,
                event: ActivityEvent::Comment {
                    author: "bob".to_string(),
                    body: "team".to_string(),
                },
                read: false,
            },
        ];
        store.save(&state).await.unwrap();
        let mut config = config();
        config.focus = passuff_config::FocusConfig {
            relations: vec![passuff_config::Involvement::Authored],
        };
        let view = Inbox::new(Arc::new(store))
            .view(&config)
            .await
            .expect("view");
        assert_eq!(view.pull_requests.len(), 1);
        assert_eq!(view.pull_requests[0].key.to_string(), "acme/api#42");
        assert_eq!(view.activity.len(), 1);
        assert_eq!(view.activity[0].id, "a1");
        assert_eq!(view.unread, 1);
    }

    #[tokio::test]
    async fn view_hides_out_of_scope_records_and_counts_visible_unread() {
        let dir = tempfile::tempdir().unwrap();
        let store = JsonStateStore::new(dir.path().join("state.json"));
        let mut state = WatcherState {
            version: 2,
            ..WatcherState::default()
        };
        let mut account = crate::domain::AccountState {
            login: "octo".to_string(),
            last_check_at: None,
            pull_requests: Default::default(),
        };
        let mut watched =
            WatchedPullRequest::from_baseline(&authored(), "2026-11-02T10:00:00Z".to_string());
        watched.repository = "acme/api".to_string();
        watched.number = 42;
        account
            .pull_requests
            .insert("acme/api#42".to_string(), watched.clone());
        let mut other = watched.clone();
        other.repository = "acme/web".to_string();
        other.number = 7;
        account
            .pull_requests
            .insert("acme/web#7".to_string(), other);
        state.accounts.insert("personal".to_string(), account);
        state.activity = vec![
            ActivityRecord {
                id: "a1".to_string(),
                key: PullRequestKey::new("acme/api".to_string(), 42),
                observed_at: "2026-11-02T10:00:00Z".to_string(),
                occurred_at: None,
                event: crate::domain::ActivityEvent::Comment {
                    author: "alice".to_string(),
                    body: "hi".to_string(),
                },
                read: false,
            },
            ActivityRecord {
                id: "a2".to_string(),
                key: PullRequestKey::new("acme/web".to_string(), 7),
                observed_at: "2026-11-02T10:00:00Z".to_string(),
                occurred_at: None,
                event: crate::domain::ActivityEvent::Comment {
                    author: "bob".to_string(),
                    body: "hi".to_string(),
                },
                read: false,
            },
        ];
        store.save(&state).await.unwrap();
        let config = CoreConfig {
            accounts: Default::default(),
            events: Default::default(),
            watch: passuff_config::WatchConfig {
                mode: passuff_config::WatchMode::Selected,
                repositories: vec!["acme/api".to_string()],
                ignored_pull_requests: Vec::new(),
            },
            focus: passuff_config::FocusConfig::default(),
        };
        let view = Inbox::new(Arc::new(store))
            .view(&config)
            .await
            .expect("view");
        assert_eq!(view.pull_requests.len(), 1);
        assert_eq!(view.activity.len(), 1);
        assert_eq!(view.unread, 1);
        assert_eq!(view.scope_label, "acme/api");
    }
}
