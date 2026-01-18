use bevy::{
    ecs::{
        component::Component,
        message::Message,
        system::{Commands, Query, Res, ResMut},
    },
    math::UVec2,
    time::Time,
};

use crate::world::{
    buildings::extractor::{Extractor, ExtractorSystems},
    WorldMap,
};

#[derive(Message)]
pub struct PlaceBuilding {
    pub position: UVec2,
    pub size: UVec2,
    pub building_type: BuildingType,
}

#[derive(Clone, Eq, Hash, PartialEq, Debug)]
pub enum BuildingType {
    Building1,
    Building2,
    Building3,
}

#[derive(Component)]
pub enum BuildingTypeTest {
    ExtractorType(Extractor),
}

impl From<&Building> for BuildingTypeTest {
    fn from(value: &Building) -> Self {
        let size = value.get_size();
        let position = value.get_position();
        let r#type = &value.building_type;

        match r#type {
            BuildingType::Building1 => {
                BuildingTypeTest::ExtractorType(Extractor::new(size, position))
            }
            BuildingType::Building2 => {
                BuildingTypeTest::ExtractorType(Extractor::new(size, position))
            }
            BuildingType::Building3 => {
                BuildingTypeTest::ExtractorType(Extractor::new(size, position))
            }
        }
    }
}

#[derive(Component)]
pub struct Building {
    size: UVec2,
    position: UVec2,
    building_type: BuildingType,
}

impl Building {
    pub fn size_by_type(building_type: &BuildingType) -> UVec2 {
        match building_type {
            BuildingType::Building1 => UVec2 { x: 2, y: 2 },
            BuildingType::Building2 => UVec2 { x: 4, y: 4 },
            BuildingType::Building3 => UVec2 { x: 10, y: 10 },
        }
    }

    pub fn new(building_type: BuildingType, position: UVec2) -> Self {
        let size = Self::size_by_type(&building_type);

        Self {
            size,
            position,
            building_type,
        }
    }

    pub fn get_position(&self) -> UVec2 {
        self.position
    }

    pub fn get_size(&self) -> UVec2 {
        self.size
    }
}

pub struct BuildingSystems;
impl BuildingSystems {
    pub fn update_building(
        mut buildings: Query<&mut BuildingTypeTest>,
        mut commands: Commands,
        time: Res<Time>,
        mut world_map: ResMut<WorldMap>,
    ) {
        for building in buildings.iter_mut() {
            match building.into_inner() {
                BuildingTypeTest::ExtractorType(extractor) => {
                    ExtractorSystems::update_extractor(
                        extractor,
                        &mut commands,
                        &time,
                        &mut world_map,
                    );
                }
            }
        }
    }
}
