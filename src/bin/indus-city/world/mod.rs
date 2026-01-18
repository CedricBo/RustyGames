use bevy::prelude::*;

use self::buildings::*;

mod buildings;

pub struct IndusCityWorldPlugin;

impl Plugin for IndusCityWorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(BuildingsPlugin);

        app.add_systems(Startup, setup);
    }
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d::default());
}
