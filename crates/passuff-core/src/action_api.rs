use async_trait::async_trait;
use thiserror::Error;

use crate::domain::{MergeResult, MergeStrategy, PullRequestKey, StateError};

/// The confirmed merge a consumer asks the action service to perform.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeRequest {
    pub account: String,
    pub key: PullRequestKey,
    pub strategy: MergeStrategy,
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
    async fn merge(
        &self,
        account: &str,
        key: &PullRequestKey,
        strategy: MergeStrategy,
        confirmed_head: &str,
    ) -> Result<MergeResult, ActionError>;
}
