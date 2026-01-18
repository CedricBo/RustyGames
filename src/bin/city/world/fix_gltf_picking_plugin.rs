use bevy::{prelude::*, scene::SceneInstance};

#[derive(Component)]
pub struct PickableFix();

pub struct FixGltfPickingPlugin;

impl Plugin for FixGltfPickingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, add_marker_on_load);
    }
}

fn add_marker_on_load(
    query: Query<Entity, (Added<SceneInstance>, With<PickableFix>)>,
    children_query: Query<&Children>,
    mesh_query: Query<&Mesh3d>,
    mut command: Commands,
) {
    for entity in query.iter() {
        insert_to_children(&entity, &mut command, &children_query, &mesh_query);
    }
}

fn insert_to_children(
    entity: &Entity,
    command: &mut Commands,
    children_query: &Query<&Children>,
    mesh_query: &Query<&Mesh3d>,
) {
    if let Ok(_) = mesh_query.get(*entity) {
        command.entity(*entity).insert(Pickable {
            is_hoverable: true,
            should_block_lower: true,
        });
    }

    if let Ok(children) = children_query.get(*entity) {
        for child in children {
            insert_to_children(child, command, children_query, mesh_query);
        }
    }
}
