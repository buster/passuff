use cucumber::{given, then, when};

use crate::support::World;

#[given(regex = r#"^a branch update is pending on "([^"]+)"$"#)]
async fn branch_update_pending(_world: &mut World, _key: String) {
    unimplemented!()
}

#[given(regex = r#"^GitHub reports the update as "([^"]+)"$"#)]
async fn github_update_result(_world: &mut World, _result: String) {
    unimplemented!()
}

#[when(regex = r#"^the developer opens the branch update action for "([^"]+)"$"#)]
async fn opens_branch_update_action(world: &mut World, key: String) {
    world.open_branch_update_action(&key).await;
}

#[when(regex = r#"^the developer chooses the update method "([^"]+)"$"#)]
async fn chooses_update_method(_world: &mut World, _method: String) {
    unimplemented!()
}

#[when(regex = r#"^the developer confirms the branch update$"#)]
async fn confirms_branch_update(_world: &mut World) {
    unimplemented!()
}

#[when(regex = r#"^the watcher observes the updated pull request$"#)]
async fn observes_updated(_world: &mut World) {
    unimplemented!()
}

#[then(regex = r#"^the branch update request was not sent$"#)]
async fn branch_update_not_sent(_world: &mut World) {
    unimplemented!()
}

#[then(regex = r#"^the branch update request used method "([^"]+)"$"#)]
async fn branch_update_request_method(_world: &mut World, _method: String) {
    unimplemented!()
}

#[then(regex = r#"^the branch update request used head "([^"]+)"$"#)]
async fn branch_update_request_head(_world: &mut World, _head: String) {
    unimplemented!()
}

#[then(regex = r#"^the branch update result on "([^"]+)" is "([^"]+)"$"#)]
async fn branch_update_result_on(_world: &mut World, _key: String, _expected: String) {
    unimplemented!()
}

#[then(regex = r#"^the observed head of "([^"]+)" is "([^"]+)"$"#)]
async fn observed_head(_world: &mut World, _key: String, _head: String) {
    unimplemented!()
}
