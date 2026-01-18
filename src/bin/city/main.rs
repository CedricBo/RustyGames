use bevy::prelude::*;
use bevy_dev_tools::picking_debug::{DebugPickingMode, DebugPickingPlugin};

mod world;

use bevy_rapier3d::{
    plugin::{NoUserData, RapierPhysicsPlugin},
    render::RapierDebugRenderPlugin,
};
use world::plugin::WorldPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins((MeshPickingPlugin, DebugPickingPlugin))
        .add_plugins(RapierPhysicsPlugin::<NoUserData>::default())
        .add_plugins(RapierDebugRenderPlugin::default())
        .insert_resource(DebugPickingMode::Normal)
        .add_systems(Startup, set_mesh_picking_settings)
        .add_plugins(WorldPlugin)
        .run();
}

fn set_mesh_picking_settings(mut settings: ResMut<MeshPickingSettings>) {
    settings.require_markers = true;
}
