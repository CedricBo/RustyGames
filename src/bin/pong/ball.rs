use bevy::{ecs::component::Component, math::Vec2};

#[derive(Component)]
pub struct Ball
{
    size: f32,
    velocity: Vec2,
    direction: f32,
    speed: f32,
    max_speed: f32,
    speed_ratio: f32
}

impl Ball
{
    pub fn new(size: f32, direction: f32, initial_speed: f32, max_speed: f32, speed_ratio: f32) -> Self
    {
        Self {
            size,
            // velocity: velocity.normalize() * speed,
            velocity: Vec2::from_angle(direction).normalize() * initial_speed,
            direction,
            speed: initial_speed,
            max_speed,
            speed_ratio
        }
    }

    pub fn set_direction(&mut self, direction: Vec2)
    {
        self.velocity = direction.normalize() * self.speed;
    }

    pub fn set_speed(&mut self, speed: f32)
    {
        self.speed = speed.min(self.max_speed);

        self.velocity = self.velocity.normalize() * self.speed;
    }

    pub fn get_speed(&self) -> f32
    {
        self.speed
    }

    pub fn get_size(&self) -> f32
    {
        self.size
    }

    pub fn get_velocity(&self) -> Vec2
    {
        self.velocity
    }

    pub fn multiply_velocity(&mut self, factor: Vec2)
    {
        let speed = self.get_speed();

        self.velocity *= factor;
        self.velocity = self.velocity.normalize() * speed;
    }
}