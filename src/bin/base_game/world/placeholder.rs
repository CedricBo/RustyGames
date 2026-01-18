use bevy::{
    app::{App, Plugin, Startup, Update},
    asset::{Assets, Handle},
    camera::{visibility::Visibility, Camera},
    color::Color,
    ecs::{
        component::Component,
        entity::Entity,
        message::{Message, MessageReader, MessageWriter},
        observer::On,
        query::With,
        resource::Resource,
        schedule::IntoScheduleConfigs,
        system::{Commands, Query, Res, ResMut, Single},
    },
    input::{mouse::MouseButton, ButtonInput},
    math::{primitives::Rectangle, URect, UVec2, Vec3, Vec3Swizzles},
    mesh::{Mesh, Mesh2d},
    picking::{
        events::{Pointer, Press},
        pointer::PointerButton,
        Pickable,
    },
    platform::collections::HashMap,
    sprite_render::{ColorMaterial, MeshMaterial2d},
    transform::components::{GlobalTransform, Transform},
    window::Window,
};

use crate::world::{
    buildings::{Building, BuildingType, PlaceBuilding},
    utils::get_coverage,
    WorldMap, WorldPlugin,
};

#[derive(Eq, Hash, PartialEq, Clone)]
pub enum PlaceholderType {
    Building1,
    Building2,
    Building3,
}

#[derive(Message)]
pub struct SpawnPlaceholder(pub PlaceholderType);

impl Into<BuildingType> for PlaceholderType {
    fn into(self) -> BuildingType {
        match self {
            PlaceholderType::Building1 => BuildingType::Building1,
            PlaceholderType::Building2 => BuildingType::Building2,
            PlaceholderType::Building3 => BuildingType::Building3,
        }
    }
}

#[derive(Resource, Default)]
struct PlaceholderMeshCache(HashMap<PlaceholderType, Handle<Mesh>>);

#[derive(Resource, Default)]
struct PlaceholderMaterialCache(HashMap<PlaceholderType, Handle<ColorMaterial>>);

#[derive(Component)]
pub struct Placeholder {
    pub size: UVec2,
    pub position: UVec2,

    pub is_valid: bool,
    pub placeholder_type: PlaceholderType,
}

pub struct PlaceholderPlugin;

impl Plugin for PlaceholderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlaceholderMeshCache>()
            .init_resource::<PlaceholderMaterialCache>()
            .add_observer(Self::on_place_placeholder)
            .add_message::<SpawnPlaceholder>()
            .add_systems(Startup, Self::init_resources_cache)
            .add_systems(
                Update,
                (
                    Self::create_placeholder,
                    Self::toggle_placeholder_on_press,
                    Self::place_placeholder_on_cursor,
                )
                    .chain(),
            );
    }
}

impl PlaceholderPlugin {
    fn init_resources_cache(
        mut material_cache: ResMut<PlaceholderMaterialCache>,
        mut mesh_cache: ResMut<PlaceholderMeshCache>,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<ColorMaterial>>,
    ) {
        let material_map = &mut material_cache.0;
        let mesh_map = &mut mesh_cache.0;

        let placeable_buildings = [
            (
                PlaceholderType::Building1,
                Color::linear_rgba(0.0, 1.0, 1.0, 0.3),
            ),
            (
                PlaceholderType::Building2,
                Color::linear_rgba(1.0, 1.0, 0.0, 0.3),
            ),
            (
                PlaceholderType::Building3,
                Color::linear_rgba(0.0, 0.0, 1.0, 0.3),
            ),
        ]
        .into_iter()
        .map(|(key, color)| {
            let building_type = key.clone().into();

            (
                key.clone(),
                ColorMaterial::from_color(color),
                Rectangle::from_size(
                    WorldPlugin::CASE_SPACING * Building::size_by_type(&building_type).as_vec2(),
                ),
            )
        });

        for (ref r#type, color, mesh) in placeable_buildings {
            material_map.insert(r#type.clone(), materials.add(color));
            mesh_map.insert(r#type.clone(), meshes.add(mesh));
        }
    }

    fn toggle_placeholder_on_press(
        mouse_input: Res<ButtonInput<MouseButton>>,
        placeholder: Query<Entity, With<Placeholder>>,
        mut commands: Commands,
    ) {
        if mouse_input.just_pressed(MouseButton::Right) {
            if let Ok(entity) = placeholder.single() {
                commands.entity(entity).despawn();
            }
        }
    }

    fn create_placeholder(
        material_cache: Res<PlaceholderMaterialCache>,
        mesh_cache: Res<PlaceholderMeshCache>,
        mut commands: Commands,
        mut spawn_placeholder_event: MessageReader<SpawnPlaceholder>,
        placeholder: Option<Single<Entity, With<Placeholder>>>,
    ) {
        for ev in spawn_placeholder_event.read() {
            let placeholder_type = ev.0.clone();
            let building_type = placeholder_type.clone().into();
            let size = Building::size_by_type(&building_type);
            let offset = WorldPlugin::offset_from_size(size);

            if let Some(ref placeholder) = placeholder {
                commands.entity(**placeholder).despawn();
            }

            commands
                .spawn((
                    Placeholder {
                        size,
                        position: UVec2::ZERO,
                        is_valid: false,
                        placeholder_type: placeholder_type.clone(),
                    },
                    Transform::from_xyz(0., 0., 0.2),
                    Visibility::default(),
                ))
                .with_child((
                    Transform::from_translation(offset),
                    Mesh2d::from(mesh_cache.0.get(&placeholder_type.clone()).unwrap().clone()),
                    MeshMaterial2d::from(
                        material_cache
                            .0
                            .get(&placeholder_type.clone())
                            .unwrap()
                            .clone(),
                    ),
                ));
        }
    }

    fn on_place_placeholder(
        mut trigger: On<Pointer<Press>>,
        placeholder: Option<Single<&mut Placeholder>>,
        pickables: Query<&Pickable>,
        mut ev_place_building: MessageWriter<PlaceBuilding>,
    ) {
        trigger.propagate(false);

        println!("Target: {}", trigger.event().entity);

        if trigger.event().button != PointerButton::Primary {
            return;
        }

        if let Ok(pickable) = pickables.get(trigger.original_event_target()) {
            if pickable.should_block_lower {
                return;
            }
        }

        if let Some(mut placeholder) = placeholder {
            if placeholder.is_valid {
                placeholder.is_valid = false;

                ev_place_building.write(PlaceBuilding {
                    position: placeholder.position,
                    size: placeholder.size,
                    building_type: placeholder.placeholder_type.clone().into(),
                });
            }
        }
    }

    pub fn place_placeholder_on_cursor(
        windows: Single<&Window>,
        camera_query: Query<(&Camera, &GlobalTransform)>,
        mut placeholder: Query<(&mut Transform, &mut Placeholder)>,
        buildings: Query<&Building>,
        world_map: Res<WorldMap>,
    ) {
        let window = windows.into_inner();

        if let Some(cursor_pos) = window.cursor_position() {
            if let Ok((camera, camera_transform)) = camera_query.single() {
                let world_pos = camera
                    .viewport_to_world(camera_transform, cursor_pos)
                    .unwrap();

                if let Ok((mut position, mut placeholder)) = placeholder.single_mut() {
                    let cursor_case = (world_pos.origin.xy() / WorldPlugin::CASE_SPACING).round();

                    let min_limit = (placeholder.size.as_vec2() / 2.).floor();
                    let max_limit =
                        (world_map.size.as_vec2() - (placeholder.size.as_vec2() / 2.)).floor();

                    let clamped = cursor_case.clamp(min_limit, max_limit);

                    let cursor_position = clamped * WorldPlugin::CASE_SPACING;
                    let target_position = Vec3::from((cursor_position, 0.2));
                    let placeholder_position = clamped.as_uvec2();

                    if placeholder_position != placeholder.position {
                        placeholder.position = placeholder_position;

                        position.translation = target_position;

                        Self::validate_placeholder(&mut placeholder, &mut buildings.iter());
                    }
                }
            }
        }
    }

    pub fn validate_placeholder<'a>(
        placeholder: &mut Placeholder,
        buildings: &mut impl Iterator<Item = &'a Building>,
    ) {
        placeholder.is_valid =
            buildings.all(|building| !Self::has_collision_with_building(&placeholder, &building));
    }

    pub fn has_collision_with_building(placeholder: &Placeholder, building: &Building) -> bool {
        let (a_min, a_max) = get_coverage(placeholder.position, placeholder.size);
        let a_rect = URect::from_corners(a_min, a_max);

        let (b_min, b_max) = get_coverage(building.get_position(), building.get_size());
        let b_rect = URect::from_corners(b_min, b_max);

        !a_rect.intersect(b_rect).is_empty()
    }
}
