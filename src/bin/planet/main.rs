use bevy::{
    color::palettes::tailwind::*, ecs::event, input::mouse::MouseWheel,
    picking::pointer::PointerInteraction, prelude::*,
};

#[derive(Component)]
struct ZoomSettings {
    min: f32,
    max: f32,
    speed: f32,
    target: Vec3,
}

#[derive(Component)]
struct HitMarker;

// sphere radius used by setup
const SPHERE_RADIUS: f32 = 1.0;

#[derive(Resource, Default)]
struct ClickPoints {
    points: Vec<Vec3>,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(MeshPickingPlugin)
        .insert_resource(ClickPoints::default()) // <-- add resource
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                camera_wheel_zoom,
                draw_mesh_intersections,
                print_position_on_click,
                draw_arc_from_clicks, // <-- draw the arc every frame
            ),
        )
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Simple sphere
    commands.spawn((
        Mesh3d(meshes.add(Mesh::from(Sphere::new(SPHERE_RADIUS)))),
        MeshMaterial3d(materials.add(Color::WHITE)),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

    // Camera with zoom settings
    commands.spawn((
        Camera3d { ..default() },
        Transform::from_xyz(0.0, 2.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
        ZoomSettings {
            min: 1.0,   // minimum distance to target
            max: 30.0,  // maximum distance to target
            speed: 1.5, // zoom sensitivity
            target: Vec3::ZERO,
        },
    ));
}

fn camera_wheel_zoom(
    mut mouse_wheel_events: MessageReader<MouseWheel>,
    mut query: Query<(&ZoomSettings, &mut Transform), With<Camera3d>>,
) {
    // Sum wheel deltas this frame (can be >1 if multiple events)
    let scroll: f32 = mouse_wheel_events.read().map(|e| e.y).sum();
    if scroll == 0.0 {
        return;
    }

    for (settings, mut transform) in query.iter_mut() {
        // vector from camera to target
        let to_target = settings.target - transform.translation;
        let dist = to_target.length();
        if dist == 0.0 {
            continue;
        }
        let dir = to_target / dist;

        // Decrease distance when scrolling up (positive y) -> zoom in
        let desired_dist = (dist - scroll * settings.speed).clamp(settings.min, settings.max);

        transform.translation = settings.target - dir * desired_dist;
    }
}

fn draw_mesh_intersections(pointers: Query<&PointerInteraction>, mut gizmos: Gizmos) {
    for (point, normal) in pointers
        .iter()
        .filter_map(|interaction| interaction.get_nearest_hit())
        .filter_map(|(_entity, hit)| hit.position.zip(hit.normal))
    {
        gizmos.sphere(point, 0.05, RED_500);
        gizmos.arrow(point, point + normal.normalize() * 0.5, PINK_100);
    }
}

// replace or keep your print_position_on_click but push clicks into ClickPoints
fn print_position_on_click(
    mut event: MessageReader<Pointer<Press>>,
    mut gizmos: Gizmos,
    mut click_points: ResMut<ClickPoints>,
    entities: Query<&Transform>,
) {
    for event in event.read() {
        if let Some(hit_position) = event.hit.position {
            gizmos.sphere(hit_position, 0.1, BLUE_500);

            // keep last two clicks
            click_points.points.push(hit_position);
            if click_points.points.len() > 2 {
                click_points.points.remove(0);
            }

            let target_position = entities.get(event.event_target()).unwrap();
            println!("Clicked at position: {:?}", hit_position);
            println!("- target at position: {:?}", target_position);
        }
    }
}

// Draw an arc (great-circle) between two points on the sphere using Gizmos
fn draw_arc_from_clicks(click_points: Res<ClickPoints>, mut gizmos: Gizmos) {
    if click_points.points.len() != 2 {
        return;
    }
    let a = click_points.points[0].normalize() * SPHERE_RADIUS;
    let b = click_points.points[1].normalize() * SPHERE_RADIUS;

    let arc = great_circle_points(a, b, 64); // sample 64 segments
    for i in 0..arc.len() - 1 {
        gizmos.line(arc[i], arc[i + 1], GREEN_500);
    }
}

// compute N+1 points along the great-circle (slerp)
fn great_circle_points(a: Vec3, b: Vec3, segments: usize) -> Vec<Vec3> {
    let a_n = a.normalize();
    let b_n = b.normalize();
    let dot = a_n.dot(b_n).clamp(-1.0, 1.0);
    let theta = dot.acos();

    if theta.abs() < 1e-6 {
        return vec![a_n * SPHERE_RADIUS];
    }

    let mut pts = Vec::with_capacity(segments + 1);
    for i in 0..=segments {
        let t = i as f32 / segments as f32;
        let s1 = ((1.0 - t) * theta).sin();
        let s2 = (t * theta).sin();
        let denom = theta.sin();
        let point_dir = (a_n * s1 + b_n * s2) / denom;
        pts.push(point_dir.normalize() * SPHERE_RADIUS);
    }
    pts
}
