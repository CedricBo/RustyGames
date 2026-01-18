use std::f32;

use bevy::{
    gltf::GltfMeshName,
    input::mouse::{MouseMotion, MouseWheel},
    prelude::*,
    scene::SceneInstance,
};
use bevy_rapier3d::prelude::{
    ActiveCollisionTypes, ActiveEvents, Collider, CollisionEvent, ComputedColliderShape, RigidBody,
    Sensor, TriMeshFlags,
};
pub struct WorldPlugin;

use crate::world::{
    building::BuildingPlugin,
    construction_mode::{ConstructionModePlugin, ToggleConstructionMode},
};

#[derive(Message)]
pub struct PlaceBuilding(pub Vec3, pub f32, pub Handle<Scene>);

#[derive(Component)]
pub struct ColliderInfo {
    pub parent: Entity,
}

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(BuildingPlugin)
            .add_plugins(ConstructionModePlugin);

        app.add_message::<PlaceBuilding>();

        app.add_systems(Startup, init);

        app.add_systems(
            Update,
            (
                rotate_camera_with_right_click,
                move_camera_with_keyboard,
                zoom_camera_with_scroll,
                construction_mode_with_keyboard,
                insert_collider_to_mesh,
            ),
        );
    }
}

fn rotate_camera_with_right_click(
    mut camera_leaf_query: Query<(&mut Transform, &ChildOf), With<Camera3d>>,
    mut transform_query: Query<&mut Transform, Without<Camera3d>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut mouse_movements: MessageReader<MouseMotion>,
) {
    let is_right_clicked = mouse_buttons.pressed(MouseButton::Right);

    if !is_right_clicked {
        return;
    }

    let (mut camera_transform, child_of) = camera_leaf_query.single_mut().unwrap();
    let mut camera_parent_transform = transform_query.get_mut(child_of.parent()).unwrap();

    for mouse_movement in mouse_movements.read() {
        let normalized = mouse_movement.delta / 100.0;

        let actual_euler_x = camera_transform.rotation.to_euler(EulerRot::XYZ).0;

        let target_euler_y = (actual_euler_x - normalized.y).clamp(-1.0, 1.0);

        camera_transform.rotation = Quat::from_euler(EulerRot::XYZ, target_euler_y, 0.0, 0.0);

        camera_parent_transform.rotate_y(-normalized.x);
    }
}

fn move_camera_with_keyboard(
    keyboard_inputs: Res<ButtonInput<KeyCode>>,
    camera_leaf_query: Query<&ChildOf, With<Camera3d>>,
    mut transform_query: Query<&mut Transform, Without<Camera3d>>,
) {
    let camera_child = camera_leaf_query.single().unwrap();
    let mut camera_transform = transform_query.get_mut(camera_child.parent()).unwrap();

    let mut speed = 0.2;

    if keyboard_inputs.pressed(KeyCode::ControlLeft) {
        speed = 0.1;
    }

    if keyboard_inputs.pressed(KeyCode::ShiftLeft) {
        speed = 1.0;
    }

    let mut movement = Vec3::ZERO;
    if keyboard_inputs.pressed(KeyCode::KeyW) {
        movement += camera_transform.forward() * speed;
    }

    if keyboard_inputs.pressed(KeyCode::KeyS) {
        movement += camera_transform.back() * speed;
    }

    if keyboard_inputs.pressed(KeyCode::KeyA) {
        movement += camera_transform.left() * speed;
    }

    if keyboard_inputs.pressed(KeyCode::KeyD) {
        movement += camera_transform.right() * speed;
    }

    if movement != Vec3::ZERO {
        camera_transform.translation += movement;
    }
}

fn zoom_camera_with_scroll(
    mut projection: Query<&mut Projection, With<Camera>>,
    mut mouse_scroll_messages: MessageReader<MouseWheel>,
) {
    let mut projection = projection.single_mut().unwrap();

    for mouse_scroll_message in mouse_scroll_messages.read() {
        match *projection {
            Projection::Perspective(ref mut perspective_projection) => {
                perspective_projection.fov =
                    (perspective_projection.fov - (mouse_scroll_message.y / 10.0)).clamp(0.5, 1.5);
            }
            _ => {}
        }
    }
}

fn init(mut commands: Commands) {
    let camera = Camera3d::default();

    commands
        .spawn((
            Transform::from_translation((0.0, 10.0, 0.0).into()),
            Visibility::Visible,
        ))
        .with_child((camera, MeshPickingCamera));

    commands.spawn((
        DirectionalLight {
            illuminance: light_consts::lux::OVERCAST_DAY,
            shadows_enabled: true,
            ..default()
        },
        Transform {
            translation: Vec3::new(0.0, 2.0, 0.0),
            rotation: Quat::from_rotation_x(-f32::consts::PI / 4.),
            ..default()
        },
    ));
}

fn construction_mode_with_keyboard(
    mut toggle_event_writer: MessageWriter<ToggleConstructionMode>,
    keyboard_inputs: Res<ButtonInput<KeyCode>>,
) {
    if keyboard_inputs.just_pressed(KeyCode::Tab) {
        toggle_event_writer.write(ToggleConstructionMode);
    }
}

fn insert_collider_to_mesh(
    mut commands: Commands,
    query: Query<(Entity, &SceneInstance), Added<SceneInstance>>,
    scene_spawner: Res<SceneSpawner>,
    mesh_query: Query<(&Mesh3d, &GltfMeshName)>,
    collider_query: Query<&Collider>,
    meshes_asset: Res<Assets<Mesh>>,
) {
    for (parent_entity, instance) in query.iter() {
        let meshes = scene_spawner
            .iter_instance_entities(**instance)
            .filter(|entity| collider_query.get(*entity).is_err()) // Filter entities that already contains collider
            .map(|entity| (entity, mesh_query.get(entity)))
            .filter(|(_, result)| result.is_ok())
            .map(|(entity, result)| (entity, result.unwrap()))
            .filter(|(_, bundle)| bundle.1.0.starts_with("Collider_"))
            .map(|(entity, bundle)| (entity, bundle.0));

        for (entity, mesh) in meshes {
            commands.entity(entity).insert((
                Collider::from_bevy_mesh(
                    meshes_asset.get(mesh).unwrap(),
                    &ComputedColliderShape::TriMesh(TriMeshFlags::all()),
                )
                .unwrap(),
                Sensor,
                ActiveEvents::COLLISION_EVENTS,
                ActiveCollisionTypes::STATIC_STATIC,
                ColliderInfo {
                    parent: parent_entity,
                },
            ));
        }

        let mut entity_command = commands.entity(parent_entity);

        entity_command.insert((Visibility::Visible));
    }
}
