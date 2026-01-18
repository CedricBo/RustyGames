use std::collections::HashMap;
use std::ops::Range;

use bevy::camera::visibility::Visibility;
use bevy::color::Alpha;
use bevy::ecs::component::Component;
use bevy::ecs::message::MessageReader;
use bevy::ecs::observer::On;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::image::{Image, ImageSampler};
use bevy::input::keyboard::KeyCode;
use bevy::input::ButtonInput;
use bevy::mesh::Mesh2d;
use bevy::picking::events::{Pointer, Press};
use bevy::picking::mesh_picking::MeshPickingPlugin;
use bevy::picking::pointer::PointerButton;
use bevy::picking::Pickable;
use bevy::render::render_resource::Extent3d;
use bevy::state::app::AppExtStates;
use bevy::state::condition::state_changed;
use bevy::state::state::{NextState, State, States};
use bevy::{
    app::{Startup, Update},
    asset::Assets,
    color::Color,
    ecs::{
        entity::Entity,
        query::With,
        resource::Resource,
        system::{Commands, ParallelCommands, Query, Res, ResMut},
    },
    math::{primitives::Rectangle, U64Vec2, UVec2, Vec2, Vec3},
    mesh::Mesh,
    sprite::Sprite,
    time::{Time, Timer, TimerMode},
    transform::components::Transform,
};
use bevy::{
    sprite::SpriteImageMode,
    sprite_render::{ColorMaterial, MeshMaterial2d},
};
use noise::core::perlin::perlin_2d;
use noise::permutationtable::PermutationTable;
use noise::utils::*;

use crate::world::buildings::BuildingTypeTest;
use crate::world::{
    buildings::{Building, BuildingSystems, PlaceBuilding},
    case::{Case, CaseComp, CaseNeedUpdate},
    case_component::CaseComponent,
    hud::HudPlugin,
    placeholder::PlaceholderPlugin,
    utils::get_coverage,
};

mod buildings;
mod case;
mod case_component;
mod hud;
mod placeholder;
mod storage;
mod utils;

pub struct Layer {
    resources: Vec<Vec<u32>>,
    generation_range: Range<u32>,
}

impl Layer {
    pub fn get_ratio(&self, amount: u32) -> f32 {
        (amount - self.generation_range.start) as f32
            / (self.generation_range.end - self.generation_range.start) as f32
    }
}

#[derive(Resource)]
pub struct WorldMap {
    size: U64Vec2,

    map: Vec<Vec<Case>>,
    layers: HashMap<CaseComponent, Layer>,

    update_color_case_timer: Timer,
}

impl WorldMap {
    pub fn new(size: U64Vec2) -> Self {
        let x: usize = size.x.try_into().unwrap();
        let y: usize = size.y.try_into().unwrap();

        let cases = vec![vec![Case::new(); x]; y];

        let mut layers = HashMap::<CaseComponent, Layer>::new();

        for (component, range) in [
            (CaseComponent::COPPER, 5..50),
            (CaseComponent::IRON, 20..1000),
        ] {
            let mut layer = Layer {
                generation_range: range.clone(),
                resources: vec![vec![0u32; x]; y],
            };

            let frange = (range.start as f64)..(range.end as f64);

            let hasher = PermutationTable::new(component.clone() as u32 * 2);

            let map = &PlaneMapBuilder::new_fn(|point| perlin_2d(point.into(), &hasher))
                .set_size(size.x as usize, size.y as usize)
                .set_x_bounds(0.0, 3.0)
                .set_y_bounds(0.0, 3.0)
                .build();

            for (x, column) in &mut layer.resources.iter_mut().enumerate() {
                for (y, case) in &mut column.iter_mut().enumerate() {
                    let amount = (((map.get_value(x, y) + 1.0) / 2.0)
                        * (frange.end - frange.start))
                        + frange.start;

                    *case = amount as u32;
                }
            }

            layers.insert(component, layer);
        }

        Self {
            size,
            map: cases,
            layers,
            update_color_case_timer: Timer::from_seconds(0.5, TimerMode::Repeating),
        }
    }

    pub fn get_component_amount(&self, component: CaseComponent, x: usize, y: usize) -> u32 {
        self.layers
            .get(&component)
            .map_or(0, |layer| layer.resources[x][y])
    }

    pub fn consume_component(
        &mut self,
        component: CaseComponent,
        x: usize,
        y: usize,
        amount: u32,
    ) -> Option<u32> {
        match self.layers.get_mut(&component) {
            Some(layer) => match &mut layer.resources[x][y] {
                0 => None,
                stored => {
                    let min = amount.min(*stored);

                    *stored -= min;

                    Some(min)
                }
            },
            None => None,
        }
    }
}

#[derive(States, Debug, Hash, Eq, PartialEq, Clone, Default)]
pub enum DisplayedLayer {
    #[default]
    COPPER,
    IRON,
}

#[derive(Resource, Default, Debug)]
pub struct GlobalStorage(HashMap<CaseComponent, u32>);

#[derive(Resource)]
pub struct SelectedBuilding(Entity);

#[derive(Component)]
pub struct WorldTexture {
    pub displayed_layer: DisplayedLayer,
}

impl Into<CaseComponent> for DisplayedLayer {
    fn into(self) -> CaseComponent {
        match self {
            DisplayedLayer::COPPER => CaseComponent::COPPER,
            DisplayedLayer::IRON => CaseComponent::IRON,
        }
    }
}

impl From<CaseComponent> for DisplayedLayer {
    fn from(value: CaseComponent) -> Self {
        match value {
            CaseComponent::IRON => DisplayedLayer::IRON,
            CaseComponent::COPPER => DisplayedLayer::COPPER,
            CaseComponent::SILVER => todo!(),
            CaseComponent::GOLD => todo!(),
            CaseComponent::MAGNESIUM => todo!(),
            CaseComponent::COAL => todo!(),
            CaseComponent::ALUMINIUM => todo!(),
            CaseComponent::SIZE => panic!("CaseComponent::SIZE should not be used"),
        }
    }
}

pub struct WorldPlugin {}

impl bevy::app::Plugin for WorldPlugin {
    fn build(&self, app: &mut bevy::prelude::App) {
        app.insert_resource(WorldMap::new((1000, 1000).into()));
        app.init_resource::<GlobalStorage>();

        app.add_event::<PlaceBuilding>();
        app.init_state::<DisplayedLayer>();

        app.add_plugins(HudPlugin {});
        app.add_plugins(MeshPickingPlugin);

        app.add_systems(Startup, Self::init_renderable_cases)
            .add_plugins(PlaceholderPlugin {})
            .add_systems(Update, Self::on_place_building)
            .add_systems(Update, Self::update_layout_from_keyboard)
            .add_systems(
                Update,
                (
                    BuildingSystems::update_building,
                    Self::update_world_map_timer,
                    Self::update_cases_color,
                ),
            )
            .add_systems(
                Update,
                Self::on_displayed_layout_changed.run_if(state_changed::<DisplayedLayer>),
            );
    }
}

impl WorldPlugin {
    const CASE_SPACING: Vec2 = Vec2 { x: 15., y: 15. };

    fn offset_from_size(size: UVec2) -> Vec3 {
        Vec3 {
            x: ((size.x) % 2) as f32 * (Self::CASE_SPACING.x / 2.),
            y: ((size.y) % 2) as f32 * (Self::CASE_SPACING.y / 2.),
            z: 0.,
        }
    }

    pub fn init_renderable_cases(
        mut commands: Commands,
        world_map: ResMut<WorldMap>,
        mut images: ResMut<Assets<Image>>,
    ) {
        let world_map = world_map.into_inner();

        for (layer, color) in [
            (CaseComponent::COPPER, Color::linear_rgb(0.7, 0.2, 0.)),
            (CaseComponent::IRON, Color::linear_rgb(1.0, 0., 0.)),
        ] {
            let mut image = Image::default();

            let displayed_layer = match layer {
                CaseComponent::IRON => DisplayedLayer::IRON,
                CaseComponent::COPPER => DisplayedLayer::COPPER,
                CaseComponent::SILVER => todo!(),
                CaseComponent::GOLD => todo!(),
                CaseComponent::MAGNESIUM => todo!(),
                CaseComponent::COAL => todo!(),
                CaseComponent::ALUMINIUM => todo!(),
                CaseComponent::SIZE => panic!("CaseComponent::SIZE shoud not be used"),
            };

            image.resize(Extent3d {
                width: world_map.size.x as u32,
                height: world_map.size.y as u32,
                depth_or_array_layers: 1,
            });

            image.sampler = ImageSampler::nearest();

            if let Some(layer) = world_map.layers.get(&layer) {
                for (x, column) in layer.resources.iter().enumerate() {
                    for (y, case) in column.iter().enumerate() {
                        let ratio = layer.get_ratio(*case);
                        let _ = image.set_color_at(x as u32, y as u32, color.with_alpha(ratio));

                        world_map.map[x][y].entity = commands
                            .spawn((CaseComp {
                                index: UVec2 {
                                    x: x as u32,
                                    y: y as u32,
                                },
                            },))
                            .id();
                    }
                }
            }

            let mut sprite = Sprite::from_image(images.add(image));

            sprite.custom_size = Some(world_map.size.as_vec2() * Self::CASE_SPACING);
            // sprite.anchor = Anchor::BottomLeft;
            sprite.image_mode = SpriteImageMode::Auto;
            sprite.flip_y = true;

            commands.spawn((
                sprite,
                Transform::from_xyz(0., 0., 0.),
                WorldTexture { displayed_layer },
                Visibility::Hidden,
                Pickable::IGNORE,
            ));
        }
    }

    pub fn on_place_building(
        mut ev_place_building: MessageReader<PlaceBuilding>,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<ColorMaterial>>,
        mut commands: Commands,
        world_map: Res<WorldMap>,
    ) {
        for ev in ev_place_building.read() {
            let size = ev.size;
            let offset = Self::offset_from_size(size);
            let (min_coverage, max_coverage) = get_coverage(ev.position, size);

            let mut covered_cases_index: Vec<UVec2> = Vec::new();

            for x in min_coverage.x..max_coverage.x {
                for y in min_coverage.y..max_coverage.y {
                    covered_cases_index.push(UVec2 { x, y });
                }
            }

            // let covered_ressource_total = covered_cases_index.iter().fold(0, |total, index| {
            //     total
            //         + world_map.get_component_amount(
            //             CaseComponent::COPPER,
            //             index.x as usize,
            //             index.y as usize,
            //         )
            // });

            commands
                .spawn((
                    Transform::from_translation(
                        ((ev.position.as_vec2() * Self::CASE_SPACING), 0.1).into(),
                    ),
                    Visibility::default(),
                ))
                .with_children(|builder| {
                    let building = Building::new(ev.building_type.clone(), ev.position);

                    builder
                        .spawn((
                            Transform::from_translation(offset),
                            BuildingTypeTest::from(&building),
                            building,
                            Mesh2d::from(
                                meshes
                                    .add(Rectangle::from_size(Self::CASE_SPACING * size.as_vec2())),
                            ),
                            MeshMaterial2d::from(materials.add(ColorMaterial::from_color(
                                Color::linear_rgba(0., 1., 0., 0.1),
                            ))),
                        ))
                        .observe(Self::on_click_building);
                });
        }
    }

    pub fn update_world_map_timer(world_map: ResMut<WorldMap>, time: Res<Time>) {
        let world_map = world_map.into_inner();

        world_map.update_color_case_timer.tick(time.delta());
    }

    pub fn update_cases_color(
        world_textures: Query<(&Sprite, &WorldTexture)>,
        mut images: ResMut<Assets<Image>>,
        cases: Query<(Entity, &CaseComp), With<CaseNeedUpdate>>,
        world_map: Res<WorldMap>,
        commands: ParallelCommands,
    ) {
        if !world_map.update_color_case_timer.just_finished() {
            return;
        }

        for (layer_texture, world_texture) in world_textures.iter() {
            let image = images.get_mut(layer_texture.image.id()).unwrap();

            let displayed_layer = world_texture.displayed_layer.clone();
            let component: CaseComponent = displayed_layer.into();
            let layer = world_map.layers.get(&component).unwrap();

            for (entity, case) in cases.iter() {
                let index = case.index;
                let amount = world_map.get_component_amount(
                    component.clone(),
                    index.x as usize,
                    index.y as usize,
                );
                let ratio = layer.get_ratio(amount);

                let _ = image.set_color_at(
                    case.index.x,
                    case.index.y,
                    image
                        .get_color_at(case.index.x, case.index.y)
                        .unwrap()
                        .with_alpha(ratio),
                );

                commands.command_scope(|mut commands| {
                    commands.entity(entity).remove::<CaseNeedUpdate>();
                });
            }
        }
    }

    fn update_layout_from_keyboard(
        keyboard: Res<ButtonInput<KeyCode>>,
        mut next_layer_state: ResMut<NextState<DisplayedLayer>>,
    ) {
        for key in keyboard.get_just_pressed() {
            let layer = match key {
                KeyCode::Digit1 => Some(DisplayedLayer::COPPER),
                KeyCode::Digit2 => Some(DisplayedLayer::IRON),
                _ => None,
            };

            if let Some(layer) = layer {
                next_layer_state.set(layer);
            }
        }
    }

    fn on_displayed_layout_changed(
        layer_state: Res<State<DisplayedLayer>>,
        layers: Query<(&WorldTexture, &mut Visibility)>,
    ) {
        println!("{:?}", layer_state);

        for (world_texture, mut visibility) in layers {
            let displayed = world_texture.displayed_layer == *layer_state.get();

            *visibility = if displayed {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
    }

    fn on_click_building(
        trigger: On<Pointer<Press>>,
        selected_building: Option<ResMut<SelectedBuilding>>,
        mut commands: Commands,
    ) {
        if trigger.button != PointerButton::Primary {
            return;
        }

        if let Some(mut selected) = selected_building {
            selected.0 = trigger.original_event_target();
        } else {
            commands.insert_resource(SelectedBuilding(trigger.original_event_target()));
        }
    }
}
