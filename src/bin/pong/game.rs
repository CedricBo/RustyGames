use bevy::prelude::*;

use bevy_rapier2d::prelude::{
        ActiveEvents, Ccd, Collider, Friction, GravityScale, LockedAxes, RapierContextColliders,
        RapierContextSimulation, RapierRigidBodySet, Restitution, RigidBody, Sleeping, Velocity,
    };

use crate::ball::Ball;

#[derive(Component)]
pub struct ControlledPaddle;

#[derive(Component)]
pub struct PlayerPaddle;

#[derive(Component)]
pub struct PlayerHorizontalBase;

#[derive(Component)]
pub struct OpponentHorizontalBase;

#[derive(Component)]
pub struct PlayerScore {
    score: u16,
}

#[derive(Component)]
pub struct OpponentScore {
    score: u16,
}

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum GameState {
    #[default]
    MainMenu,
    InGame,
}

#[derive(Resource)]
pub struct BallParameters
{
    pub initial_speed: f32,
    pub speed_ratio: f32
}

#[derive(Component, Clone)]
pub struct Paddle {
    speed: f32,
    size: Vec2,
}

pub fn setup_terrain(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    window: Single<&mut Window>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let font = asset_server.load("fonts/Roboto-Bold.ttf");
    let text_font = TextFont {
        font: font.clone(),
        font_size: 64.0,
        ..Default::default()
    };

    commands.spawn((
        Text2d::new("0"),
        text_font.clone(),
        Transform::from_translation(Vec3::new(window.width() / 3.0, window.height() / 3.0, 0.0)),
        TextColor(Color::linear_rgba(1.0, 1.0, 1.0, 0.3)),
        OpponentScore { score: 0 },
    ));

    commands.spawn((
        Text2d::new("0"),
        text_font.clone(),
        Transform::from_translation(Vec3::new(-window.width() / 3.0, window.height() / 3.0, 0.0)),
        TextColor(Color::linear_rgba(1.0, 1.0, 1.0, 0.3)),
        PlayerScore { score: 0 },
    ));

    commands.spawn((
        Mesh2d::from(meshes.add(Rectangle::new(window.width(), 40.))),
        MeshMaterial2d::from(materials.add(ColorMaterial {
            color: Color::linear_rgba(1.0, 1.0, 1.0, 1.0),
            ..Default::default()
        })),
        Collider::cuboid(window.width() / 2.0, 20.),
        Transform::from_translation(Vec3::new(0.0, window.height() / 2.0, 0.0)),
        Restitution::new(1.0),
        Friction::new(0.0),
    ));

    commands.spawn((
        Mesh2d::from(meshes.add(Rectangle::new(window.width(), 40.))),
        MeshMaterial2d::from(materials.add(ColorMaterial {
            color: Color::linear_rgba(1.0, 1.0, 1.0, 1.0),
            ..Default::default()
        })),
        Collider::cuboid(window.width() / 2.0, 20.),
        Transform::from_translation(Vec3::new(0.0, -window.height() / 2.0, 0.0)),
        Restitution::new(1.0),
        Friction::new(0.0),
    ));

    commands.spawn((
        Mesh2d::from(meshes.add(Rectangle::new(40.0, window.height()))),
        MeshMaterial2d::from(materials.add(ColorMaterial {
            color: Color::linear_rgba(1.0, 1.0, 1.0, 1.0),
            ..Default::default()
        })),
        Collider::cuboid(20., window.height() / 2.0),
        Transform::from_translation(Vec3::new(window.width() / 2.0, 0.0, 0.0)),
        Restitution::new(1.0),
        Friction::new(0.0),
        OpponentHorizontalBase,
    ));

    commands.spawn((
        Mesh2d::from(meshes.add(Rectangle::new(40.0, window.height()))),
        MeshMaterial2d::from(materials.add(ColorMaterial {
            color: Color::linear_rgba(1.0, 1.0, 1.0, 1.0),
            ..Default::default()
        })),
        Collider::cuboid(20., window.height() / 2.0),
        Transform::from_translation(Vec3::new(-window.width() / 2.0, 0.0, 0.0)),
        Restitution::new(1.0),
        Friction::new(0.0),
        PlayerHorizontalBase,
    ));
}

pub fn create_paddles(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    let sprite = asset_server.load("sprite/paddle.png");

    let paddle_size = Vec2::new(20.0, 140.0);

    let player_paddle = Paddle {
        speed: 5.0,
        size: paddle_size.clone(),
    };

    let half_size = player_paddle.size / 2.0;

    let vertices = [
        Vec2::new(-half_size.x, half_size.y),
        Vec2::new(-half_size.x, -half_size.y),
        Vec2::new(0., -half_size.y),
        Vec2::new(half_size.x, -20.),
        Vec2::new(half_size.x, 20.),
        Vec2::new(0., half_size.y),
    ];

    let paddle_collider = Collider::polyline(
        vertices.to_vec(),
        Some(vec![[0, 1], [1, 2], [2, 3], [3, 4], [4, 5], [5, 0]]),
    );

    commands.spawn((
        Transform::from_translation(Vec3::new(-500.0, 0.0, 0.0)),
        ControlledPaddle,
        paddle_collider.clone(),
        Restitution::new(1.0),
        Friction::new(0.0),
        Ccd::enabled(),
        RigidBody::KinematicVelocityBased,
        LockedAxes::ROTATION_LOCKED,
        GravityScale(0.0),
        Velocity {
            ..Default::default()
        },
        player_paddle,
        PlayerPaddle,
        Sprite::from_image(sprite.clone()),
    ));

    let opponent_paddle = Paddle {
        speed: 5.0,
        size: paddle_size,
    };

    commands.spawn((
        Transform::from_translation(Vec3::new(500.0, 0.0, 0.0))
            .with_rotation(Quat::from_rotation_z(180.0f32.to_radians())),
        paddle_collider.clone(),
        Restitution::new(1.0),
        Friction::new(0.0),
        Ccd::enabled(),
        RigidBody::KinematicVelocityBased,
        LockedAxes::ROTATION_LOCKED,
        GravityScale(0.0),
        Velocity {
            ..Default::default()
        },
        opponent_paddle,
        Sprite::from_image(sprite),
    ));
}

pub fn create_ball(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let ball = Ball::new(10.0, 0.0f32.to_radians(), 7.0, 11.0, 1.03);

    commands.spawn((
        Transform::from_translation(Vec3::new(0.0, 0.0, 0.0)),
        Mesh2d::from(meshes.add(Circle::new(10.0))),
        MeshMaterial2d::from(materials.add(Color::linear_rgb(1.0, 0.0, 0.0))),
        Collider::ball(ball.get_size()),
        Velocity {
            linvel: ball.get_velocity() * 100.0,
            ..Default::default()
        },
        Restitution::new(1.0),
        Sleeping::disabled(),
        RigidBody::Dynamic,
        LockedAxes::ROTATION_LOCKED,
        GravityScale(0.0),
        ActiveEvents::COLLISION_EVENTS,
        Friction::new(0.0),
        Ccd::enabled(),
        ball,
    ));
}

pub fn control_paddle(
    keyboard: Res<ButtonInput<KeyCode>>,
    // mut query: Query<(&ControlledPaddle, &Paddle, &mut Transform)>,
    mut query: Query<(&Paddle, &mut Velocity, &Transform)>,
    window: Single<&mut Window>,
) {
    for (paddle, mut velocity, transform) in query.iter_mut() {
        if !keyboard.any_pressed([KeyCode::KeyW, KeyCode::KeyS]) {
            velocity.linvel = Vec2::ZERO;
            continue;
        }


        for key in keyboard.get_pressed().into_iter() {
            let mut speed = match key {
                KeyCode::KeyW => paddle.speed * 100.0,
                KeyCode::KeyS => -paddle.speed * 100.0,
                _ => 0.0,
            };

            speed = match speed.signum() {
                1.0 => {
                    if transform.translation.y + (window.height() / 2.0) > window.height() - paddle.size.y / 2.0 - 20.0
                    {
                        0.0
                    }
                    else
                    {
                        speed
                    }
                }
                -1.0 => {
                    if transform.translation.y + (window.height() / 2.0) < 0.0 + paddle.size.y / 2.0 + 20.0
                    {
                        0.0
                    }
                    else
                    {
                        speed
                    }
                }
                _ => { 0.0 }
            };

            velocity.linvel = Vec2::new(0.0, speed);
        }
    }
}

pub fn paddle_ball_collision(
    ball: Single<(Entity, &mut Ball)>,
    player_horizontal_base: Query<Entity, With<PlayerHorizontalBase>>,
    opponent_horizontal_base: Query<Entity, With<OpponentHorizontalBase>>,
    context_colliders: Single<&RapierContextColliders>,
    context_simulation: Single<&RapierContextSimulation>,
    rigid_body_set: Single<&RapierRigidBodySet>,
    mut player_score: Single<(&mut PlayerScore, &mut Text2d), Without<OpponentScore>>,
    mut opponent_score: Single<(&mut OpponentScore, &mut Text2d), Without<PlayerScore>>,
    paddles: Query<Entity, With<Paddle>>,
) {
    let context_colliders = context_colliders.into_inner();
    let context_simulation = context_simulation.into_inner();

    let (ball_entity, mut ball) = ball.into_inner();

    let player_horizontal_base_entity = player_horizontal_base.single();
    let opponent_horizontal_base_entity = opponent_horizontal_base.single();

    let rigid_body_set = rigid_body_set.into_inner();

    for paddle_entity in paddles.iter() {
        if let Some(cv) = context_simulation.contact_pair(
            context_colliders,
            rigid_body_set,
            ball_entity,
            paddle_entity,
        ) {
            if cv.has_any_active_contact() {
                let speed = ball.get_speed();

                ball.set_speed(speed * 1.05);

                println!("Ball speed: {}", ball.get_speed());
            }
        }
    }

    if let Some(cv) = context_simulation.contact_pair(
        context_colliders,
        rigid_body_set,
        ball_entity,
        player_horizontal_base_entity,
    ) {
        if cv.has_any_active_contact() {
            opponent_score.0.score += 1;

            opponent_score.1 .0 = opponent_score.0.score.to_string();
        }
    } else if let Some(cv) = context_simulation.contact_pair(
        context_colliders,
        rigid_body_set,
        ball_entity,
        opponent_horizontal_base_entity,
    ) {
        if cv.has_any_active_contact() {
            player_score.0.score += 1;

            player_score.1 .0 = player_score.0.score.to_string();
        }
    }
}

pub fn update_ball_speed(ball: Single<(Entity, &Ball, &mut Velocity)>) {
    let (_, ball, mut ball_velocity) = ball.into_inner();

    let speed = ball.get_speed() * 100.0;

    ball_velocity.linvel = ball_velocity.linvel.clamp_length(speed, speed);
}
