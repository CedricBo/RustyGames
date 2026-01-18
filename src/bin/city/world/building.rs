use bevy::gltf::prelude::*;
use bevy::prelude::*;

use crate::world::fix_gltf_picking_plugin::{FixGltfPickingPlugin, PickableFix};
use crate::world::plugin::PlaceBuilding;

pub struct BuildingPlugin;

#[derive(Resource, Default)]
pub struct BuildingsAssets {
    pub house: Handle<Scene>,
    pub ground: Handle<Scene>,
    pub firecamp: Handle<Scene>,
    pub tree: Handle<Scene>,
    pub tree2: Handle<Scene>,
}

#[derive(States, Debug, Hash, Eq, PartialEq, Clone)]
enum LoadingState {
    Loading,
    Loaded,
}

#[derive(Resource, Default, Debug)]
struct LoadingCounters {
    loading: u32,
    loaded: u32,
}

impl Plugin for BuildingPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FixGltfPickingPlugin);

        app.insert_state(LoadingState::Loading);
        app.insert_resource(LoadingCounters::default());

        app.insert_resource(BuildingsAssets::default());

        app.add_systems(Startup, load_resources);

        app.add_systems(Update, wait_loaded.run_if(in_state(LoadingState::Loading)));

        app.add_systems(OnEnter(LoadingState::Loaded), init_placement);
        app.add_systems(Update, place_buildings);
    }
}

fn load_resources(
    asset_server: Res<AssetServer>,
    mut assets: ResMut<BuildingsAssets>,
    mut counters: ResMut<LoadingCounters>,
) {
    let mut load_scene = |path: &str| -> Handle<Scene> {
        counters.loading += 1;

        asset_server.load(GltfAssetLabel::Scene(0).from_asset(path.to_string()))
    };

    assets.house = load_scene("models/House.gltf");
    assets.ground = load_scene("models/Ground.gltf");
    assets.firecamp = load_scene("models/Firecamp.gltf");
    assets.tree = load_scene("models/Tree.gltf");
    assets.tree2 = load_scene("models/Tree2.gltf");
}

fn wait_loaded(
    mut events: MessageReader<AssetEvent<Gltf>>,
    mut counters: ResMut<LoadingCounters>,
    mut next_state: ResMut<NextState<LoadingState>>,
) {
    for event in events.read() {
        match event {
            AssetEvent::Added { id: _id } => {
                counters.loaded += 1;

                if counters.loaded == counters.loading {
                    next_state.set(LoadingState::Loaded);
                }
            }
            _ => {}
        }
    }
}

fn init_placement(
    mut commands: Commands,
    assets: Res<BuildingsAssets>,
    mut messages: MessageWriter<PlaceBuilding>,
) {
    commands.spawn((
        SceneRoot(assets.ground.clone()),
        PickableFix {},
        Transform::from_translation(Vec3::new(10.0, 0.0, 0.0)),
    ));

    messages.write(PlaceBuilding(
        Vec3::new(20.0, 0.0, -5.0),
        0.0,
        assets.firecamp.clone(),
    ));

    messages.write(PlaceBuilding(
        Vec3::new(10.0, 0.0, 0.0),
        25.0,
        assets.house.clone(),
    ));
}

fn place_buildings(mut messages: MessageReader<PlaceBuilding>, mut commands: Commands) {
    for message in messages.read() {
        commands.spawn((
            SceneRoot(message.2.clone()),
            Transform::from_translation(message.0)
                .with_rotation(Quat::from_rotation_y(message.1.to_radians())),
            Visibility::Hidden,
        ));
    }
}
