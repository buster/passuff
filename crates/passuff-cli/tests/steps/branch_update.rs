use cucumber::{given, then, when};
use passuff_core::{BranchUpdateMethod, BranchUpdateResult};

use crate::support::World;

fn branch_update_method(value: &str) -> BranchUpdateMethod {
    match value {
        "rebase" => BranchUpdateMethod::Rebase,
        "merge base into branch" => BranchUpdateMethod::MergeBase,
        other => panic!("unknown branch update method {other}"),
    }
}

fn branch_update_result(value: &str) -> BranchUpdateResult {
    match value {
        "updated" => BranchUpdateResult::Updated,
        "failed" => BranchUpdateResult::Failed {
            reason: "merge conflict".to_string(),
        },
        other => panic!("unknown branch update result {other}"),
    }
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

#[given(regex = r#"^a branch update is pending on "([^"]+)"$"#)]
async fn branch_update_pending(world: &mut World, key: String) {
    world.set_pending_branch_update(&key);
}

#[given(regex = r#"^GitHub reports the update as "([^"]+)"$"#)]
async fn github_update_result(world: &mut World, result: String) {
    world.set_branch_update_results(vec![branch_update_result(&result)]);
}

#[when(regex = r#"^the developer opens the branch update action for "([^"]+)"$"#)]
async fn opens_branch_update_action(world: &mut World, key: String) {
    world.open_branch_update_action(&key).await;
}

#[when(regex = r#"^the developer chooses the update method "([^"]+)"$"#)]
async fn chooses_update_method(world: &mut World, method: String) {
    world.choose_update_method(&method).await;
}

#[when(regex = r#"^the developer confirms the branch update$"#)]
async fn confirms_branch_update(world: &mut World) {
    world.run_tui_press("y").await;
}

#[when(regex = r#"^the watcher observes the updated pull request$"#)]
async fn observes_updated(world: &mut World) {
    world
        .observe_updated_pull_request("acme/api#42", "9d8e7f")
        .await;
}

#[then(regex = r#"^the branch update request was not sent$"#)]
async fn branch_update_not_sent(world: &mut World) {
    assert!(
        world.branch_update_requests().is_empty(),
        "unexpected branch update requests: {:?}",
        world.branch_update_requests()
    );
}

#[then(regex = r#"^the branch update request used method "([^"]+)"$"#)]
async fn branch_update_request_method(world: &mut World, method: String) {
    let request = world
        .branch_update_requests()
        .last()
        .cloned()
        .expect("branch update request");
    assert_eq!(
        request.method,
        branch_update_method(&method),
        "branch update method"
    );
}

#[then(regex = r#"^the branch update request used head "([^"]+)"$"#)]
async fn branch_update_request_head(world: &mut World, head: String) {
    let request = world
        .branch_update_requests()
        .last()
        .cloned()
        .expect("branch update request");
    assert_eq!(request.expected_head, head);
}

#[then(regex = r#"^the branch update result on "([^"]+)" is "([^"]+)"$"#)]
async fn branch_update_result_on(world: &mut World, key: String, expected: String) {
    let pull_request = pull_request_state(world, &key);
    let reason = pull_request["branch_update_result"]["Failed"]["reason"].as_str();
    assert_eq!(
        reason,
        Some(expected.as_str()),
        "branch update result for {key}: {pull_request}"
    );
}

#[then(regex = r#"^the observed head of "([^"]+)" is "([^"]+)"$"#)]
async fn observed_head(world: &mut World, key: String, head: String) {
    let pull_request = pull_request_state(world, &key);
    assert_eq!(
        pull_request["current"]["head_oid"].as_str(),
        Some(head.as_str()),
        "observed head for {key}: {pull_request}"
    );
}
