use bevy::{
    app::{Startup, Update},
    asset::AssetServer,
    camera::visibility::Visibility,
    color::Color,
    ecs::{
        bundle::Bundle,
        change_detection::DetectChanges,
        component::Component,
        message::MessageWriter,
        observer::On,
        query::{With, Without},
        schedule::IntoScheduleConfigs,
        system::{Commands, Query, Res, ResMut, Single},
    },
    input::{keyboard::KeyCode, ButtonInput},
    picking::{
        events::{Pointer, Press},
        Pickable,
    },
    state::{
        app::AppExtStates,
        condition::in_state,
        state::{NextState, State, States},
    },
    text::{Justify, TextColor, TextFont, TextLayout},
    ui::{ui_focus_system, widget::Text, BackgroundColor, Node, UiRect, Val},
};

use crate::world::{
    buildings::BuildingTypeTest,
    case_component::CaseComponent,
    placeholder::{PlaceholderType, SpawnPlaceholder},
    GlobalStorage, SelectedBuilding,
};

#[derive(Component)]
struct StorageDisplay;

#[derive(Component)]
struct BuildingsStatsDisplay;

#[derive(Component)]
struct SelectedBuildingStats;

#[derive(Component)]
struct HudRoot;

#[derive(Component)]
struct SpawnPlaceholderOnClick(PlaceholderType);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, States)]
enum HudState {
    Open,
    #[default]
    Close,
}

pub struct HudPlugin;

impl bevy::app::Plugin for HudPlugin {
    fn build(&self, app: &mut bevy::prelude::App) {
        app.init_state::<HudState>();

        app.add_systems(Startup, Self::setup_ui)
            .add_systems(
                Update,
                (Self::update_ui, ui_focus_system).run_if(in_state(HudState::Open)),
            )
            .add_systems(Update, Self::handle_input);
    }
}

impl HudPlugin {
    fn setup_ui(mut commands: Commands, asset_server: Res<AssetServer>) {
        let font = asset_server.load("fonts/Roboto-Bold.ttf");
        let text_font = TextFont {
            font: font.clone(),
            font_size: 12.,
            ..Default::default()
        };

        fn building_node_bundle() -> impl Bundle {
            (
                Node {
                    width: Val::Px(50.),
                    height: Val::Px(50.),
                    margin: UiRect::all(Val::Px(5.)),
                    ..Default::default()
                },
                Pickable::default(),
            )
        }

        let _root = commands
            .spawn((
                Node {
                    width: Val::Vw(100.),
                    height: Val::Vh(100.),
                    flex_direction: bevy::ui::FlexDirection::Row,
                    justify_content: bevy::ui::JustifyContent::SpaceBetween,
                    ..Default::default()
                },
                Visibility::Hidden,
                Pickable::IGNORE,
                HudRoot {},
            ))
            .with_children(|builder| {
                builder
                    .spawn((
                        Node {
                            width: Val::Auto,
                            height: Val::Auto,
                            padding: UiRect::all(Val::Px(10.)),
                            flex_direction: bevy::ui::FlexDirection::Column,
                            ..Default::default()
                        },
                        Pickable::default(),
                        BackgroundColor::from(Color::linear_rgba(1., 1., 1., 0.1)),
                    ))
                    .with_children(|builder| {
                        builder.spawn((
                            Node {
                                width: Val::Auto,
                                height: Val::Auto,
                                justify_content: bevy::ui::JustifyContent::Center,
                                ..Default::default()
                            },
                            StorageDisplay {},
                            (
                                Text::new(""),
                                TextLayout::new_with_justify(Justify::Center),
                                text_font.clone(),
                                TextColor::from(Color::linear_rgb(0., 0., 0.)),
                            ),
                            Pickable::default(),
                        ));

                        builder.spawn((
                            Node {
                                width: Val::Auto,
                                height: Val::Auto,
                                justify_content: bevy::ui::JustifyContent::Center,
                                ..Default::default()
                            },
                            BuildingsStatsDisplay {},
                            (
                                Text::new(""),
                                TextLayout::new_with_justify(Justify::Center),
                                text_font.clone(),
                                TextColor::from(Color::linear_rgb(0., 0., 0.)),
                            ),
                            Pickable::default(),
                        ));

                        builder.spawn((
                            Node {
                                width: Val::Auto,
                                height: Val::Auto,
                                justify_content: bevy::ui::JustifyContent::Center,
                                ..Default::default()
                            },
                            SelectedBuildingStats {},
                            (
                                Text::new(""),
                                TextLayout::new_with_justify(Justify::Center),
                                text_font.clone(),
                                TextColor::from(Color::linear_rgb(0., 0., 0.)),
                            ),
                            Pickable::default(),
                        ));
                    });
            })
            .with_children(|builder| {
                builder
                    .spawn((
                        Node {
                            width: Val::Auto,
                            height: Val::Px(500.),
                            flex_direction: bevy::ui::FlexDirection::Column,
                            ..Default::default()
                        },
                        Pickable::default(),
                        BackgroundColor::from(Color::linear_rgba(1., 1., 1., 0.1)),
                    ))
                    .with_children(|builder| {
                        builder
                            .spawn((
                                building_node_bundle(),
                                SpawnPlaceholderOnClick(PlaceholderType::Building1),
                                BackgroundColor::from(Color::linear_rgba(1., 1., 1., 1.)),
                            ))
                            .observe(Self::on_click_buildings);

                        builder
                            .spawn((
                                building_node_bundle(),
                                SpawnPlaceholderOnClick(PlaceholderType::Building2),
                                BackgroundColor::from(Color::linear_rgba(1., 1., 1., 1.)),
                            ))
                            .observe(Self::on_click_buildings);

                        builder
                            .spawn((
                                building_node_bundle(),
                                SpawnPlaceholderOnClick(PlaceholderType::Building3),
                                BackgroundColor::from(Color::linear_rgba(1., 1., 1., 1.)),
                            ))
                            .observe(Self::on_click_buildings);
                    });
            });
    }

    fn on_click_buildings(
        trigger: On<Pointer<Press>>,
        placeholder_types: Query<&SpawnPlaceholderOnClick>,
        mut spawn_placeholder_writer: MessageWriter<SpawnPlaceholder>,
    ) {
        if let Ok(placeholder_type) = placeholder_types.get(trigger.original_event_target()) {
            spawn_placeholder_writer.write(SpawnPlaceholder(placeholder_type.0.clone()));
        }
    }

    fn update_ui(
        storage: Res<GlobalStorage>,
        mut storage_text: Single<&mut Text, With<StorageDisplay>>,
        mut buildings_stats_text: Single<
            &mut Text,
            (With<BuildingsStatsDisplay>, Without<StorageDisplay>),
        >,
        mut selected_building_stats_text: Single<
            &mut Text,
            (
                With<SelectedBuildingStats>,
                Without<StorageDisplay>,
                Without<BuildingsStatsDisplay>,
            ),
        >,
        buildings: Query<&BuildingTypeTest>,
        selected_building: Option<Res<SelectedBuilding>>,
    ) {
        if storage.is_changed() {
            let mut content = "Storage: \n".to_owned();

            for (key, value) in &storage.0 {
                content.push_str(format!("{:?}: {value}\n", key).as_str());
            }

            storage_text.0 = content;
        }

        {
            let mut content = "Buildings:\n".to_owned();

            content.push_str(format!("{}", buildings.iter().len()).as_str());

            buildings_stats_text.0 = content;
        }

        {
            selected_building_stats_text.0 = if let Some(selected) = selected_building {
                let selected = buildings.get(selected.0).unwrap();

                match selected {
                    BuildingTypeTest::ExtractorType(extractor) => {
                        let mut content =
                            format!("Extractor storage: {}\n", extractor.storage.actual);

                        for (index, ratio) in extractor.storage.get_ratios().iter().enumerate() {
                            content.push_str(
                                format!("{:?}: {ratio:.3}\n", CaseComponent::from(index)).as_str(),
                            );
                        }

                        content
                    }
                }
            } else {
                "".to_owned()
            };
        }
    }

    fn handle_input(
        keyboard: Res<ButtonInput<KeyCode>>,
        mut hud_root: Single<&mut Visibility, With<HudRoot>>,
        hud_state: Res<State<HudState>>,
        mut mut_hud_state: ResMut<NextState<HudState>>,
    ) {
        if keyboard.just_pressed(KeyCode::Tab) {
            hud_root.toggle_visible_hidden();

            mut_hud_state.set(match hud_state.get() {
                HudState::Open => HudState::Close,
                HudState::Close => HudState::Open,
            });
        }
    }
}
