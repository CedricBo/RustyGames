use bevy::prelude::*;

use super::{main_menu::MainMenu, settings_menu::SettingsMenu};

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum MenuState {
    #[default]
    MainMenu,
    Settings,
}

#[derive(Component)]
pub struct MenuEntity;

pub fn despawn_menu_entity(mut command: Commands, entities: Query<Entity, With<MenuEntity>>) {
    for entity in entities.iter() {
        command.entity(entity).despawn_recursive();
        println!("Destroy entity {:?}", entity);
    }
}

pub fn spawn_menu_layout(commands: &mut Commands) -> bevy::prelude::Entity {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceEvenly,
                ..Default::default()
            },
            MenuEntity,
        ))
        .id()
}

pub struct MenuPlugin<S: States> {
    pub state: S,
}

#[derive(Resource)]
pub struct MenuFont {
    pub text_font: TextFont,
}

impl FromWorld for MenuFont {
    fn from_world(world: &mut World) -> Self {
        let font = world
            .resource::<AssetServer>()
            .load("fonts/Roboto-Bold.ttf");

        MenuFont {
            text_font: TextFont {
                font: font.clone(),
                font_size: 64.0,
                ..Default::default()
            },
        }
    }
}

impl<S: States> Plugin for MenuPlugin<S> {
    fn build(&self, app: &mut App) {
        app.init_resource::<MenuFont>()
            .init_state::<MenuState>()
            .add_plugins(SettingsMenu {
                state: MenuState::Settings,
            })
            .add_plugins(MainMenu {
                state: MenuState::MainMenu,
            })
            .add_systems(OnExit(self.state.clone()), despawn_menu_entity);
    }
}