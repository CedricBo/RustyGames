use bevy::math::UVec2;

use crate::world::{case::Case, case_component::CaseComponent, WorldMap};

#[derive(Clone)]
pub struct Storage {
    pub actual: u128,
    pub ratio: [f64; CaseComponent::SIZE as usize],
}

impl Storage {
    pub fn new() -> Self {
        Self {
            actual: 0,
            ratio: [0.; CaseComponent::SIZE as usize],
        }
    }

    pub fn get_ratios(&self) -> &[f64; CaseComponent::SIZE as usize] {
        &self.ratio
    }

    pub fn add_component(&mut self, amount: u32, component: CaseComponent, ratio: f64) {
        if amount == 0 {
            return;
        }

        let mut temp = self.ratio.clone();
        let mut actual = self.actual;

        for item in temp.iter_mut() {
            *item *= actual as f64;
        }

        temp[component as usize] += amount as f64 * ratio;
        actual += amount as u128;

        for item in temp.iter_mut() {
            *item /= actual as f64;
        }

        self.actual = actual;
        self.ratio = temp;
    }

    pub fn add(&mut self, other: Self) {
        let mut temp = self.ratio.clone();
        let mut actual = self.actual;

        for (index, item) in temp.iter_mut().enumerate() {
            *item *= actual as f64;

            *item += other.ratio[index] * other.actual as f64;
        }

        actual += other.actual;

        for item in temp.iter_mut() {
            *item /= actual as f64;
        }

        self.actual = actual;
        self.ratio = temp;
    }

    pub fn extract(&mut self, amount: u32) -> Self {
        let min = self.actual.min(amount as u128);

        self.actual -= min;

        Self {
            actual: min,
            ratio: self.ratio.clone(),
        }
    }

    pub fn extracted_from(world_map: &mut WorldMap, index: &UVec2, amount: u32) -> Self
    {
        let amount = world_map.map[index.x as usize][index.y as usize].amount.min(amount as u128);

        Storage { actual: amount, ratio: Self::new_ratio_from(world_map, index) }
    }

    fn new_ratio_from(world_map: &mut WorldMap, index: &UVec2) -> [f64; CaseComponent::SIZE as usize]
    {
        let mut ratio = Self::new_ratios();

        for (component, _) in world_map.layers.iter() {
            let amount = world_map.get_component_amount(component.clone(), index.x as usize, index.y as usize);

            ratio[component.clone() as usize] = amount as f64 / 1000.;
        }

        ratio
    }

    fn new_ratios() -> [f64; CaseComponent::SIZE as usize]
    {
        [0.; CaseComponent::SIZE as usize]
    }
}
