use bevy::prelude::*;
mod hud;
mod world;

use crate::hud::HudPlugin;
use crate::world::IndusCityWorldPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(IndusCityWorldPlugin)
        .add_plugins(HudPlugin)
        .add_plugins(MeshPickingPlugin)
        .run();
}
