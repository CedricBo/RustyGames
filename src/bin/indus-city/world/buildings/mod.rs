use bevy::{ecs::query, prelude::*};

#[derive(Component)]
struct BuildingSlot();

#[derive(Message)]
struct PlaceBuildingOnSlot(Entity);

#[derive(Component)]
struct Building();

pub struct BuildingsPlugin;

impl Plugin for BuildingsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<PlaceBuildingOnSlot>();
        app.add_systems(Startup, Self::setup);
    }
}

struct AddBuildingSlot(Vec2, Vec2);

impl Command for AddBuildingSlot {
    fn apply(self, world: &mut World) -> () {
        let size = self.0;
        let position = self.1;

        let mesh = {
            let mut shapes = world.get_resource_mut::<Assets<Mesh>>().unwrap();

            shapes.add(Rectangle::from_size(size))
        };

        let color = {
            let mut materials = world.get_resource_mut::<Assets<ColorMaterial>>().unwrap();

            materials.add(ColorMaterial::from_color(Color::WHITE))
        };

        world
            .commands()
            .spawn((
                Mesh2d(mesh),
                MeshMaterial2d(color),
                Transform::from_translation((position, 0.0).into()),
                Pickable::default(),
                BuildingSlot {},
            ))
            .observe(Self::on_click_slot);
    }
}

impl AddBuildingSlot {
    fn on_click_slot(
        trigger: On<Pointer<Click>>,
        slots: Query<&BuildingSlot>,
        mut event_writer: MessageWriter<PlaceBuildingOnSlot>,
    ) {
        println!("Clicked! {trigger:?}");

        if let Ok(slot) = slots.get(trigger.original_event_target()) {
            event_writer.write(PlaceBuildingOnSlot(trigger.original_event_target()));

            println!("Placed! {:?}", trigger.original_event_target());
        }
    }
}

impl BuildingsPlugin {
    const GAP_BETWEEN_BUILDINGS: f32 = 90.0;
    const BUILDING_NUMBER: i32 = 10;

    fn setup(mut commands: Commands) {
        for i in 0..Self::BUILDING_NUMBER {
            let position = Vec2::new(
                i as f32 * Self::GAP_BETWEEN_BUILDINGS
                    - (((Self::BUILDING_NUMBER - 1) as f32 * Self::GAP_BETWEEN_BUILDINGS) / 2.0),
                if i % 2 == 0 { 50.0 } else { -50.0 },
            );

            commands.queue(AddBuildingSlot(Vec2 { x: 50.0, y: 50.0 }, position));
        }
    }

    // fn create_building_slots(mut commands: Commands) {}
}
