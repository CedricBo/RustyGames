use std::ops::Add;

use bevy::{audio::CpalSample, picking::pointer::PointerInteraction, prelude::*};
use bevy_rapier3d::prelude::{Collider, CollisionEvent};
use rand::distr::weighted::Weight;

use crate::world::{
    building::BuildingsAssets,
    plugin::{ColliderInfo, PlaceBuilding},
};

pub struct ConstructionModePlugin;

#[derive(Message)]
pub struct ToggleConstructionMode;

#[derive(States, Debug, Eq, PartialEq, Clone, Hash)]
enum ConstructionModeState {
    Open,
    Closed,
}

#[derive(States, Debug, Eq, PartialEq, Clone, Hash)]
enum BuildingSelectedState {
    None,
    House,
    Firecamp,
    Tree,
    Tree2,
}

#[derive(Resource)]
struct BuildingToPlace(Handle<Scene>, f32);

#[derive(Component)]
pub struct Placeholder {
    pub collision_counter: u32,
}

impl Plugin for ConstructionModePlugin {
    fn build(&self, app: &mut App) {
        app.insert_state(ConstructionModeState::Closed);
        app.insert_state(BuildingSelectedState::None);

        app.add_systems(
            Update,
            (
                update_construction_mode,
                (
                    change_building_to_place,
                    place_building_on_click,
                    rotate_placeholder,
                    move_placeholder,
                    update_placeholder_collision,
                )
                    .run_if(in_state(ConstructionModeState::Open)),
                (|state: Res<State<ConstructionModeState>>| {
                    println!("ConstructionModeState: {:?}", state.get());
                })
                .run_if(state_changed::<ConstructionModeState>),
            ),
        );

        app.add_systems(
            OnEnter(ConstructionModeState::Open),
            |mut next_state: ResMut<NextState<BuildingSelectedState>>| {
                next_state.set(BuildingSelectedState::House);
            },
        );

        app.add_systems(
            OnExit(ConstructionModeState::Open),
            |mut next_state: ResMut<NextState<BuildingSelectedState>>,
             query: Query<Entity, With<Placeholder>>,
             mut command: Commands| {
                command.entity(query.single().unwrap()).despawn();

                next_state.set(BuildingSelectedState::None);
            },
        );

        app.add_systems(
            Update,
            (on_building_selected_state_change, update_placeholder)
                .chain()
                .run_if(state_changed::<BuildingSelectedState>),
        );

        app.add_message::<ToggleConstructionMode>();
    }
}

fn update_construction_mode(
    construction_mode_state: Res<State<ConstructionModeState>>,
    mut next_state: ResMut<NextState<ConstructionModeState>>,
    mut toggle_construction_mode: MessageReader<ToggleConstructionMode>,
) {
    for _ in toggle_construction_mode.read() {
        let old = construction_mode_state.get();
        let new = match old {
            ConstructionModeState::Open => ConstructionModeState::Closed,
            ConstructionModeState::Closed => ConstructionModeState::Open,
        };

        next_state.set(new.clone());
    }
}

fn place_building_on_click(
    mut reader: MessageReader<Pointer<Press>>,
    mut writer: MessageWriter<PlaceBuilding>,
    building_to_place: Option<Res<BuildingToPlace>>,
    placeholder_query: Query<&Placeholder>,
) {
    if let Some(building_to_place) = building_to_place {
        for event in reader.read() {
            let placeholder = placeholder_query.single().unwrap();

            if let Some(position) = event.hit.position
                && event.button == PointerButton::Primary
                && placeholder.collision_counter == 0
            {
                writer.write(PlaceBuilding(
                    position,
                    building_to_place.1,
                    building_to_place.0.clone(),
                ));
            }
        }
    }
}

fn change_building_to_place(
    mut next_state: ResMut<NextState<BuildingSelectedState>>,
    inputs: Res<ButtonInput<KeyCode>>,
) {
    for input in inputs.get_just_pressed() {
        let building_type = match input {
            KeyCode::Digit1 => BuildingSelectedState::House,
            KeyCode::Digit2 => BuildingSelectedState::Firecamp,
            KeyCode::Digit3 => BuildingSelectedState::Tree,
            KeyCode::Digit4 => BuildingSelectedState::Tree2,
            _ => {
                continue;
            }
        };

        next_state.set(building_type);
    }
}

fn on_building_selected_state_change(
    state: Res<State<BuildingSelectedState>>,
    mut commands: Commands,
    assets: Res<BuildingsAssets>,
) {
    println!("BuildingSelectedState: {:?}", state);

    commands.remove_resource::<BuildingToPlace>();

    let building = match state.get() {
        BuildingSelectedState::None => return,
        BuildingSelectedState::House => &assets.house,
        BuildingSelectedState::Firecamp => &assets.firecamp,
        BuildingSelectedState::Tree => &assets.tree,
        BuildingSelectedState::Tree2 => &assets.tree2,
    };

    commands.insert_resource(BuildingToPlace(building.clone(), 0.0));
}

fn update_placeholder(
    building_to_place: Option<Res<BuildingToPlace>>,
    placeholder: Query<(Entity, &Transform), With<Placeholder>>,
    mut commands: Commands,
) {
    if let None = building_to_place {
        return;
    }

    let translation = if let Ok((entity, transform)) = placeholder.single() {
        commands.entity(entity).despawn();

        transform.translation
    } else {
        Vec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    };

    commands.spawn((
        SceneRoot(building_to_place.unwrap().0.clone()),
        Placeholder {
            collision_counter: 0,
        },
        Transform::from_translation(translation),
        Visibility::Visible,
    ));
}

pub fn move_placeholder(
    pointers: Query<&PointerInteraction>,
    mut query: Query<(Entity, &mut Transform), With<Placeholder>>,
) {
    if let Ok((_, mut placeholder_transform)) = query.single_mut() {
        for interaction in pointers.iter() {
            if let Some((_, position)) = interaction.get_nearest_hit()
                && let Some(position) = position.position
            {
                placeholder_transform.translation = position;
            }
        }
    }
}

fn rotate_placeholder(
    mut query: Query<&mut Transform, With<Placeholder>>,
    building_to_place: Option<ResMut<BuildingToPlace>>,
    inputs: Res<ButtonInput<KeyCode>>,
) {
    if let Ok(mut transform) = query.single_mut() {
        if let Some(mut building_to_place) = building_to_place {
            if inputs.pressed(KeyCode::KeyQ) {
                building_to_place.1 -= 1.0;
            } else if inputs.pressed(KeyCode::KeyE) {
                building_to_place.1 += 1.0;
            }

            transform.rotation = Quat::from_rotation_y(building_to_place.1.to_radians());
        }
    }
}

fn update_placeholder_collision(
    mut reader: MessageReader<CollisionEvent>,
    mut placeholder_query: Query<(Entity, &mut Placeholder)>,
    collider_info_query: Query<&ColliderInfo>,
) {
    if let Ok((placeholder_entity, mut placeholder)) = placeholder_query.single_mut() {
        for event in reader.read() {
            let (entity1, entity2, diff) = match event {
                CollisionEvent::Started(entity, entity1, _) => (entity, entity1, 1),
                CollisionEvent::Stopped(entity, entity1, _) => (entity, entity1, -1),
            };

            let parent_entities = (
                collider_info_query.get(*entity1),
                collider_info_query.get(*entity2),
            );

            if parent_entities.0.is_ok() && parent_entities.1.is_ok() {
                let infos = (parent_entities.0.unwrap(), parent_entities.1.unwrap());

                if (infos.0.parent == placeholder_entity || infos.1.parent == placeholder_entity)
                    && infos.0.parent != infos.1.parent
                {
                    placeholder.collision_counter = placeholder.collision_counter.add_amp(diff);
                    println!("Apply diff {diff}");
                }
            }

            println!("Collision counter {}", placeholder.collision_counter);
        }
    }
}
