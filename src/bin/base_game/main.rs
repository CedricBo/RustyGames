use bevy::{diagnostic::FrameTimeDiagnosticsPlugin, input::mouse::{AccumulatedMouseScroll}, prelude::*};

use crate::world::WorldPlugin;

mod world;

#[derive(Resource)]
struct Main {
    timer: Timer
}

fn main() {
    let mut app = App::new();

    app.insert_resource(Main{ timer: Timer::from_seconds(1.0, TimerMode::Repeating)});

    app.add_plugins(FrameTimeDiagnosticsPlugin::default());

    use bevy::diagnostic::LogDiagnosticsPlugin;
    app.add_plugins(LogDiagnosticsPlugin::default());

    app.add_plugins(DefaultPlugins{})
        .add_systems(Startup, init_camera)
        .add_systems(Update, camera_control)
        .add_systems(Update, count_frame)
        .add_plugins(WorldPlugin{})
        .run();
}

fn init_camera(
    mut commands: Commands
)
{
    commands.spawn(Camera2d);
}

fn camera_control(
    camera: Single<(&mut Projection, &mut Transform), With<Camera2d>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mouse_wheel: Res<AccumulatedMouseScroll>,
) {
    let mut direction = Vec3::ZERO;
    let mut speed = 5.0;
    let zoom_step = 0.10;

    let (projection, mut transform) = camera.into_inner();

    match projection.into_inner()
    {
        Projection::Orthographic(ref mut orthographic_projection) => {
            orthographic_projection.scale *= 1. + (zoom_step * -mouse_wheel.delta.y);

            speed = (orthographic_projection.scale * 3.0).max(1.0);
        },
        _ => ()
    }

    if keyboard_input.pressed(KeyCode::KeyW) {
        direction.y += 1.0;
    }
    if keyboard_input.pressed(KeyCode::KeyS) {
        direction.y -= 1.0;
    }
    if keyboard_input.pressed(KeyCode::KeyA) {
        direction.x -= 1.0;
    }
    if keyboard_input.pressed(KeyCode::KeyD) {
        direction.x += 1.0;
    }

    if direction != Vec3::ZERO {
        transform.translation += direction * speed;
    }
}

fn count_frame(
    time: Res<Time>,
    mut main: ResMut<Main>,

)
{
    main.timer.tick(time.delta());

    if main.timer.just_finished()
    {

    }
}