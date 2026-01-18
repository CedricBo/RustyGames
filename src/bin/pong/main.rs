use bevy::{
    DefaultPlugins,
    app::{App, Startup, Update},
    camera::Camera2d,
    ecs::system::Commands,
    state::{app::AppExtStates, condition::in_state, state::OnEnter},
};
use bevy_rapier2d::{
    parry::shape::Ball,
    plugin::{NoUserData, RapierPhysicsPlugin},
};

use pong_lib::{game::*, plugins::menu::MenuPlugin};

pub fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);

    commands.insert_resource(BallParameters {
        initial_speed: 5.0,
        speed_ratio: 1.03,
    });
}

fn main() {
    let mut app = App::new();

    app.add_plugins(DefaultPlugins)
        .init_state::<GameState>()
        .add_plugins(RapierPhysicsPlugin::<NoUserData>::pixels_per_meter(250.0))
        .add_systems(Startup, setup)
        .add_plugins(MenuPlugin {
            state: GameState::MainMenu,
        })
        .add_systems(
            OnEnter(GameState::InGame),
            (setup_terrain, create_paddles, create_ball).run_if(in_state(GameState::InGame)),
        )
        .add_systems(
            Update,
            (control_paddle, paddle_ball_collision, update_ball_speed)
                .run_if(in_state(GameState::InGame)),
        );

    app.run();
}
