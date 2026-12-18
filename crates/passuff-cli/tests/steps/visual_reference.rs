use cucumber::then;

use crate::support::World;

#[then(regex = r#"^record visual reference "([^"]+)"$"#)]
async fn record_visual_reference(world: &mut World, target: String) {
    world.record_visual_reference(&target);
}
