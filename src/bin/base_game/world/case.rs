use bevy::{
    ecs::{component::Component, entity::Entity},
    math::UVec2,
};

#[derive(Clone)]
pub struct Case {
    pub entity: Entity,
    pub amount: u128,
}

#[derive(Component)]
pub struct CaseComp {
    pub index: UVec2,
}

#[derive(Component)]
pub struct CaseNeedUpdate;

impl Case {
    pub fn new() -> Self {
        Self {
            entity: Entity::PLACEHOLDER,
            amount: 10000000,
        }
    }

    pub fn extract(&mut self, amount: u32) -> u32 {
        let min = self.amount.min(amount as u128);

        self.amount -= min;

        min as u32
    }
}
