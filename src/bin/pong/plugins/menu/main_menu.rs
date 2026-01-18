use bevy::prelude::*;

use crate::{game::GameState, plugins::menu::menu_plugin::{spawn_menu_layout, MenuEntity}};

use super::menu_plugin::{despawn_menu_entity, MenuFont, MenuState};

pub struct MainMenu<S: States>
{
    pub state: S
}

impl<S: States> Plugin for MainMenu<S> {
    fn build(&self, app: &mut App) {
        app
            .add_systems(OnEnter(self.state.clone()), create_menu)
            .add_systems(OnExit(self.state.clone()), despawn_menu_entity);
    }
}

fn create_menu(
    mut commands: Commands,
    menu_font: Res<MenuFont>
) {
    println!("Create Menu");

    let menu_layout = spawn_menu_layout(&mut commands);

    commands
        .spawn((
            Button {},
            Node {
                width: Val::Px(300.),
                height: Val::Px(80.0),
                align_content: AlignContent::Center,
                justify_content: JustifyContent::Center,
                ..Default::default()
            },
            BackgroundColor(Color::WHITE),
        ))
        .observe(on_click_start())
        .with_child((
            Text::new("Start"),
            menu_font.text_font.clone(),
            TextColor(Color::linear_rgb(0.0, 0.0, 0.0)),
        ))
        .set_parent(menu_layout);

    commands
        .spawn((
            Node {
                width: Val::Px(300.),
                height: Val::Px(80.0),
                align_content: AlignContent::Center,
                justify_content: JustifyContent::Center,
                ..Default::default()
            },
            BackgroundColor(Color::WHITE),
        ))
        .observe(on_click_settings())
        .with_child((
            Text::new("Settings"),
            menu_font.text_font.clone(),
            TextColor(Color::linear_rgb(0.0, 0.0, 0.0)),
        ))
        .set_parent(menu_layout);
}

fn on_click_start() -> impl Fn(Trigger<'_, Pointer<Down>>, ResMut<'_, NextState<GameState>>) {
    |ev, mut state| {
        if ev.button == PointerButton::Primary {
            state.set(GameState::InGame);
        }
    }
}

fn on_click_settings() -> impl Fn(Trigger<'_, Pointer<Down>>, ResMut<'_, NextState<MenuState>>) {
    |ev, mut state| {
        if ev.button == PointerButton::Primary {
            state.set(MenuState::Settings);
        }
    }
}