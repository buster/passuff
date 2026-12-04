use cucumber::{given, then, when};
use passuff_core::{AllowedMergeMethods, MergeResult, MergeState, PrState, ReviewDecision};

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
            "merge commit" => continue,
            other => panic!("unknown merge method {other}"),
        }
    }
    methods
}

#[given(regex = r#"^the head of "([^"]+)" is "([^"]+)"$"#)]
async fn head_is(world: &mut World, key: String, head: String) {
    world.set_head(&key, &head);
}

#[given(regex = r#"^the head of "([^"]+)" observed by "([^"]+)" is "([^"]+)"$"#)]
async fn head_is_for_account(world: &mut World, key: String, account: String, head: String) {
    world.set_account_head(&account, &key, &head);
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

fn merge_result_value(name: &str) -> MergeResult {
    match name {
        "merged" => MergeResult::Merged,
        "enqueued" => MergeResult::Enqueued,
        "pending" => MergeResult::Pending {
            uuid: "merge-uuid-1".to_string(),
        },
        "failed" => MergeResult::Failed {
            reason: "branch protection".to_string(),
        },
        other => panic!("unknown merge result {other}"),
    }
}

#[given(regex = r#"^GitHub reports the merge as "([^"]+)"$"#)]
async fn github_merge_result(world: &mut World, result: String) {
    world.set_merge_results(vec![merge_result_value(&result)]);
}

#[given(regex = r#"^GitHub reports the merge as "([^"]+)" then "([^"]+)"$"#)]
async fn github_merge_result_then(world: &mut World, first: String, second: String) {
    world.set_merge_results(vec![
        merge_result_value(&first),
        merge_result_value(&second),
    ]);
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
async fn confirms_merge(world: &mut World) {
    world.run_tui_press("y").await;
}

#[when(regex = r#"^passuff restarts$"#)]
async fn passuff_restarts(world: &mut World) {
    world.run_tui_start().await;
}

#[when(regex = r#"^the head of "([^"]+)" changes to "([^"]+)"$"#)]
async fn head_changes(world: &mut World, key: String, head: String) {
    world.set_head(&key, &head);
}

#[when(regex = r#"^the watcher observes the merged pull request$"#)]
async fn observes_merged(world: &mut World) {
    world.observe_merged_pull_request().await;
}

#[then(regex = r#"^the merge request names "([^"]+)"$"#)]
async fn merge_request_names(world: &mut World, key: String) {
    let named = world
        .merge_requests()
        .iter()
        .any(|request| request.key.to_string() == key);
    assert!(named, "no merge request names {key}");
}

#[then(regex = r#"^the merge request was not sent$"#)]
async fn merge_request_not_sent(world: &mut World) {
    assert!(
        world.merge_requests().is_empty(),
        "unexpected merge requests: {:?}",
        world.merge_requests()
    );
}

#[given(regex = r#"^the merge gateway will fail with "([^"]+)"$"#)]
async fn merge_gateway_fails(world: &mut World, reason: String) {
    world.set_merge_gateway_failure(&reason);
}

#[when(regex = r#"^a merge starts pending for "([^"]+)"$"#)]
async fn merge_becomes_pending(world: &mut World, key: String) {
    world.set_pending_merge(&key);
}

#[when(regex = r#"^the review decision on "([^"]+)" changes to "([^"]+)"$"#)]
async fn review_decision_changes(world: &mut World, key: String, value: String) {
    world.set_review_decision(&key, review_decision(&value));
}

#[when(regex = r#"^the merge state on "([^"]+)" changes to "([^"]+)"$"#)]
async fn merge_state_changes(world: &mut World, key: String, value: String) {
    world.set_merge_state(&key, merge_state(&value));
}

#[when(regex = r#"^the pull request "([^"]+)" closes$"#)]
async fn pull_request_closes(world: &mut World, key: String) {
    world.set_observed_state(&key, PrState::Closed);
}

#[then(regex = r#"^the merge request used strategy "([^"]+)"$"#)]
async fn merge_request_strategy(world: &mut World, strategy: String) {
    let request = world
        .merge_requests()
        .last()
        .cloned()
        .expect("merge request");
    assert_eq!(
        request.strategy.label(),
        strategy,
        "merge strategy {:?}",
        request.strategy
    );
}

#[then(regex = r#"^the merge request used head "([^"]+)"$"#)]
async fn merge_request_head(world: &mut World, head: String) {
    let request = world
        .merge_requests()
        .last()
        .cloned()
        .expect("merge request");
    assert_eq!(request.expected_head, head);
}

#[then(regex = r#"^the merge request used the async channel$"#)]
async fn merge_request_async(world: &mut World) {
    let request = world
        .merge_requests()
        .last()
        .cloned()
        .expect("merge request");
    assert!(request.stacked, "expected the async merge channel");
}

#[then(regex = r#"^the merge request used the synchronous channel$"#)]
async fn merge_request_sync(world: &mut World) {
    let request = world
        .merge_requests()
        .last()
        .cloned()
        .expect("merge request");
    assert!(!request.stacked, "expected the synchronous merge channel");
}

fn pull_request_state(world: &World, key: &str) -> serde_json::Value {
    let state = world.state_json();
    state["accounts"]
        .as_object()
        .and_then(|accounts| {
            accounts
                .values()
                .find_map(|account| account["pull_requests"].get(key).cloned())
        })
        .unwrap_or_else(|| panic!("missing pull request {key} in {state}"))
}

#[then(regex = r#"^the pending action on "([^"]+)" is (cleared|present)$"#)]
async fn pending_action_state(world: &mut World, key: String, expected: String) {
    let pull_request = pull_request_state(world, &key);
    let pending = !pull_request["pending_action"].is_null();
    assert_eq!(
        pending,
        expected == "present",
        "pending action state for {key}: {pull_request}"
    );
}

#[then(regex = r#"^the own merge marker on "([^"]+)" is cleared$"#)]
async fn own_merge_cleared(world: &mut World, key: String) {
    let pull_request = pull_request_state(world, &key);
    assert_eq!(
        pull_request["own_merge"].as_bool(),
        Some(false),
        "own merge marker for {key}: {pull_request}"
    );
}

#[then(regex = r#"^the merge result on "([^"]+)" is "([^"]+)"$"#)]
async fn merge_result_on(world: &mut World, key: String, expected: String) {
    let pull_request = pull_request_state(world, &key);
    let reason = pull_request["merge_result"]["Failed"]["reason"].as_str();
    assert_eq!(
        reason,
        Some(expected.as_str()),
        "merge result for {key}: {pull_request}"
    );
}

#[given(regex = r#"^the account "([^"]+)" does not watch "([^"]+)"$"#)]
async fn account_does_not_watch(world: &mut World, label: String, key: String) {
    world.remove_watched(&label, &key);
}

#[when(regex = r#"^the account "([^"]+)" loses write access to "([^"]+)"$"#)]
async fn loses_write_access(world: &mut World, label: String, repository: String) {
    world.set_viewer_permission(&label, &repository, "READ");
}

#[then(regex = r#"^the merge was answered within "(\d+)" seconds$"#)]
async fn merge_within(world: &mut World, seconds: u64) {
    let elapsed = world.merge_elapsed.expect("merge elapsed");
    assert!(
        elapsed <= std::time::Duration::from_secs(seconds),
        "merge took {elapsed:?}"
    );
}
