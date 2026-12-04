use async_trait::async_trait;
use thiserror::Error;

use crate::domain::{
    BranchUpdateMethod, BranchUpdateResult, MergeResult, MergeStrategy, PullRequestKey, StateError,
};

/// The confirmed merge a consumer asks the action service to perform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeRequest {
    pub watching_account: String,
    pub acting_account: String,
    pub key: PullRequestKey,
    pub strategy: MergeStrategy,
    pub confirmed_head: String,
}

/// The confirmed branch update a consumer asks the action service to perform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchUpdateRequest {
    pub watching_account: String,
    pub acting_account: String,
    pub key: PullRequestKey,
    pub method: BranchUpdateMethod,
    pub confirmed_head: String,
}

#[derive(Debug, Error)]
pub enum ActionError {
    #[error("state error: {0}")]
    State(#[from] StateError),
    #[error("{0}")]
    Message(String),
}

/// The write actions a consumer may request on a watched pull request.
#[async_trait]
pub trait PullRequestActions: Send + Sync {
    async fn merge(&self, request: &MergeRequest) -> Result<MergeResult, ActionError>;
    async fn update_branch(
        &self,
        request: &BranchUpdateRequest,
    ) -> Result<BranchUpdateResult, ActionError>;
}
