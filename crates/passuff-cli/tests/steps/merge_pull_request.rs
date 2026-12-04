use cucumber::{given, then, when};
use passuff_core::{AllowedMergeMethods, MergeState, PullRequestStack, ReviewDecision};

use crate::support::World;

fn review_decision(value: &str) -> ReviewDecision {
    match value {
        "approved" => ReviewDecision::Approved,
        "changes requested" => ReviewDecision::ChangesRequested,
        "review required" => ReviewDecision::ReviewRequired,
        other => panic!("unknown review decision {other}"),
    }
}

fn merge_state(value: &str) -> MergeState {
    match value {
        "clean" => MergeState::Clean,
        "blocked" => MergeState::Blocked,
        "behind" => MergeState::Behind,
        "dirty" => MergeState::Dirty,
        "draft" => MergeState::Draft,
        "unstable" => MergeState::Unstable,
        "unknown" => MergeState::Unknown,
        "has hooks" => MergeState::HasHooks,
        other => panic!("unknown merge state {other}"),
    }
}

fn allowed_methods(value: &str) -> AllowedMergeMethods {
    let mut methods = AllowedMergeMethods::default();
    let value = value.replace('"', "");
    for part in value.split(" and ").flat_map(|part| part.split(',')) {
        match part.trim() {
            "squash" => methods.squash = true,
            "rebase" => methods.rebase = true,
            "merge commit" => {}
            other => panic!("unknown merge method {other}"),
        }
    }
    methods
}

#[given(regex = r#"^the head of "([^"]+)" is "([^"]+)"$"#)]
async fn head_is(world: &mut World, key: String, head: String) {
    world.set_head(&key, &head);
}

#[given(regex = r#"^the review decision on "([^"]+)" is "([^"]+)"$"#)]
async fn review_decision_on(world: &mut World, key: String, value: String) {
    world.set_review_decision(&key, review_decision(&value));
}

#[given(regex = r#"^the merge state on "([^"]+)" is "([^"]+)"$"#)]
async fn merge_state_on(world: &mut World, key: String, value: String) {
    world.set_merge_state(&key, merge_state(&value));
}

#[given(regex = r#"^the repository "([^"]+)" allows "(.*)"$"#)]
async fn repository_allows(world: &mut World, repository: String, value: String) {
    world.set_allowed_merge_methods(&repository, allowed_methods(&value));
}

#[given(regex = r#"^the account "([^"]+)" (can|cannot) write to "([^"]+)"$"#)]
async fn account_write(world: &mut World, label: String, ability: String, repository: String) {
    let permission = if ability == "can" { "WRITE" } else { "READ" };
    world.set_viewer_permission(&label, &repository, permission);
}

#[given(
    regex = r#"^GitHub reports stack (\d+) for "([^"]+)" at position (\d+) of (\d+) with base "([^"]+)"$"#
)]
async fn github_stack(
    world: &mut World,
    number: u64,
    key: String,
    position: u64,
    size: u64,
    base: String,
) {
    world.set_stack(
        &key,
        PullRequestStack {
            number,
            size,
            position,
            base,
        },
    );
}

#[given(regex = r#"^GitHub reports the merge as "([^"]+)"$"#)]
async fn github_merge_result(_world: &mut World, _result: String) {
    unimplemented!("merge result configured in the merge execution batch");
}

#[given(regex = r#"^a merge is pending on "([^"]+)"$"#)]
async fn merge_pending(world: &mut World, key: String) {
    world.set_pending_merge(&key);
}

#[when(regex = r#"^the developer opens the merge action for "([^"]+)"$"#)]
async fn opens_merge_action(world: &mut World, key: String) {
    world.open_merge_action(&key).await;
}

#[when(regex = r#"^the developer confirms the merge$"#)]
async fn confirms_merge(_world: &mut World) {
    unimplemented!("merge confirmation wired in the merge execution batch");
}

#[when(regex = r#"^the head of "([^"]+)" changes to "([^"]+)"$"#)]
async fn head_changes(world: &mut World, key: String, head: String) {
    world.set_head(&key, &head);
}

#[when(regex = r#"^the watcher observes the merged pull request$"#)]
async fn observes_merged(_world: &mut World) {
    unimplemented!("own-merge observation wired in the own-merge batch");
}

#[then(regex = r#"^the merge request names "([^"]+)"$"#)]
async fn merge_request_names(_world: &mut World, _key: String) {
    unimplemented!("merge request inspected in the merge execution batch");
}

#[then(regex = r#"^the merge request was not sent$"#)]
async fn merge_request_not_sent(_world: &mut World) {
    unimplemented!("merge request inspected in the merge execution batch");
}
