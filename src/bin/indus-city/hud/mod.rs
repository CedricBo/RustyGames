use bevy::prelude::*;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_hud);
    }
}

fn setup_hud(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font = asset_server.load("fonts/Roboto-Bold.ttf");
    let text_font = TextFont {
        font: font.clone(),
        font_size: 12.,

        ..Default::default()
    };

    commands
        .spawn((
            Node {
                width: Val::Px(180.0),
                justify_content: bevy::ui::JustifyContent::Center,

                ..Default::default()
            },
            BackgroundColor::from(Color::WHITE),
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("HUD: Indus City"),
                TextColor::from(Color::BLACK),
                TextLayout::new_with_justify(Justify::Center),
                text_font.clone(),
            ));
        });
}
