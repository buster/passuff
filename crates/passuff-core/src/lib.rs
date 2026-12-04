//! UI-agnostic core for passuff.

pub mod action;
pub mod action_api;
pub mod classifier;
pub mod credential;
pub mod cycle;
pub mod domain;
pub mod github;
pub mod inbox;
pub mod state;

pub use action::ActionService;
pub use action_api::{ActionError, BranchUpdateRequest, MergeRequest, PullRequestActions};
pub use classifier::{classify, Classification, ClassifiedEvent};
pub use credential::{CredentialError, CredentialSource, GhLogin, SystemCredentialSource};
pub use cycle::PassuffCore;
pub use domain::{
    excerpt, Account, AccountFailure, AccountFailureKind, AccountState, ActivityEvent,
    ActivityRecord, AllowedMergeMethods, ApiAllowance, AuthoredPullRequest, Baseline,
    BranchUpdateMethod, BranchUpdateResult, ChangeProbe, ChangeSignal, CiResult, CiState, Comment,
    CoreError, CurrentObservation, LoginSet, MergeResult, MergeState, MergeStrategy, Notification,
    PendingAction, PrState, ProbePullRequest, PullRequestKey, PullRequestStack, RefreshReport,
    Review, ReviewComment, ReviewDecision, ScopeSnapshot, StateError, WatchedPullRequest,
    WatcherState,
};
pub use github::{
    AccountObservation, AccountProbe, DiscoveredPullRequest, Discovery, GitHubApiAdapter,
    GitHubError, GitHubGateway, GitHubWriteGateway,
};
pub use inbox::{
    effective_time, is_approximate, AccountView, Inbox, InboxService, InboxView, PullRequestView,
    ReadOutcome,
};
pub use state::{JsonStateStore, SnapshotStore};
