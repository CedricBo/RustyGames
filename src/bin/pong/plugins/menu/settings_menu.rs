use bevy::{
    color::palettes::tailwind::{GRAY_100, GRAY_400},
    prelude::*,
};

use crate::game::BallParameters;

use super::menu_plugin::{despawn_menu_entity, spawn_menu_layout, MenuFont, MenuState};

#[derive(Event)]
struct MyEvent;

pub struct SettingsMenu<S: States> {
    pub state: S,
}

impl<S: States> SettingsMenu<S> {

}

impl<S: States> Plugin for SettingsMenu<S> {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(self.state.clone()), setup)
            .add_systems(OnExit(self.state.clone()), despawn_menu_entity)
            .add_systems(Update, update_ball_speed_text.run_if(on_event::<MyEvent>))
            // .add_systems(
            //     Update,
            //     update_ball_speed_param,
            // )
            ;
    }
}

fn setup(mut commands: Commands, menu_font: Res<MenuFont>, ball_parameter: Res<BallParameters>) {
    let menu_layout = spawn_menu_layout(&mut commands);

    commands
        .spawn((
            Button {},
            Node {
                width: Val::Px(300.),
                height: Val::Px(80.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..Default::default()
            },
            BackgroundColor(Color::WHITE),
        ))
        .observe(on_click_back())
        .with_child((
            Text::new("Back"),
            menu_font.text_font.clone(),
            TextColor(Color::linear_rgb(0.0, 0.0, 0.0)),
        ))
        .set_parent(menu_layout);

    spawn_value(
        &mut commands,
        menu_layout,
        menu_font,
        &ball_parameter.initial_speed,
    );
}

fn on_click_back() -> impl Fn(Trigger<'_, Pointer<Down>>, ResMut<'_, NextState<MenuState>>) {
    |ev, mut state| {
        if ev.button == PointerButton::Primary {
            state.set(MenuState::MainMenu);
        }
    }
}

fn spawn_value(commands: &mut Commands, parent: Entity, menu_font: Res<MenuFont>, value: &f32) {
    let value_layout = commands
        .spawn(create_value_layout())
        .set_parent(parent)
        .id();

    commands
        .spawn((
            Node {
                width: Val::Px(50.),
                height: Val::Px(50.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..Default::default()
            },
            BackgroundColor(Color::WHITE),
            Button {},
        ))
        .with_child((
            Text::new("-"),
            menu_font.text_font.clone().with_font_size(42.0),
            TextColor(Color::linear_rgb(0.0, 0.0, 0.0)),
        ))
        .observe(update_ball_speed(-1.0))
        .set_parent(value_layout);

    commands
        .spawn((
            Node {
                width: Val::Px(200.),
                height: Val::Px(50.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..Default::default()
            },
            BackgroundColor(GRAY_400.into()),
        ))
        .with_child((
            Text::new(value.to_string()),
            menu_font.text_font.clone().with_font_size(42.0),
            TextColor(Color::linear_rgb(0.0, 0.0, 0.0)),
        ))
        .set_parent(value_layout);

    commands
        .spawn((
            Node {
                width: Val::Px(50.),
                height: Val::Px(50.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..Default::default()
            },
            BackgroundColor(Color::WHITE),
            Button {},
        ))
        .with_child((
            Text::new("+"),
            menu_font.text_font.clone().with_font_size(42.0),
            TextColor(Color::linear_rgb(0.0, 0.0, 0.0)),
        ))
        .observe(update_ball_speed(1.0))
        .set_parent(value_layout);
}

fn create_value_layout() -> impl Bundle {
    (
        Node {
            width: Val::Px(300.),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            border: UiRect::px(1., 1., 1., 1.),
            ..Default::default()
        },
        BorderColor(Color::linear_rgb(1., 0., 0.)),
    )
}

fn update_ball_speed(value: f32) -> impl Fn(Trigger<Pointer<Down>>, ResMut<BallParameters>) {
    move |ev, mut parameters| {
        if ev.button == PointerButton::Primary {
            parameters.initial_speed += value;

            println!("New value is {}", parameters.initial_speed);
        }
    }
}

fn update_ball_speed_param(
    interaction_query: Query<&Interaction, (Changed<Interaction>, With<Button>)>,
    world: &mut World
) {
    for interaction in interaction_query.into_iter() {
        match interaction {
            Interaction::Pressed => { world.resource_mut::<Events<MyEvent>>().send(MyEvent); },
            _ => (),
        };
    }
}

fn update_ball_speed_text(
) {
    println!("Update !");
}

