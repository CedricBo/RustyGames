use bevy::{
    ecs::system::{Commands, Res},
    math::UVec2,
    time::{Time, Timer},
};

use crate::world::{case::CaseNeedUpdate, storage::Storage, utils::get_coverage, WorldMap};

pub struct Extractor {
    covered_cases_index: Vec<UVec2>,

    pub storage: Storage,

    update_timer: Timer,
}

impl Extractor {
    pub fn new(size: UVec2, position: UVec2) -> Self {
        let (min_coverage, max_coverage) = get_coverage(position, size);

        let mut covered_cases_index: Vec<UVec2> = Vec::new();

        for x in min_coverage.x..max_coverage.x {
            for y in min_coverage.y..max_coverage.y {
                covered_cases_index.push(UVec2 { x, y });
            }
        }

        Self {
            covered_cases_index,
            storage: Storage::new(),
            update_timer: Timer::from_seconds(0.3, bevy::time::TimerMode::Repeating),
        }
    }
}

pub struct ExtractorSystems;
impl ExtractorSystems {
    pub fn update_extractor(
        extractor: &mut Extractor,
        commands: &mut Commands,
        time: &Res<Time>,
        world_map: &mut WorldMap,
    ) {
        extractor.update_timer.tick(time.delta());

        if !extractor.update_timer.just_finished() {
            return;
        }

        let covered_indices: Vec<UVec2> = extractor.covered_cases_index.iter().cloned().collect();
        for index in covered_indices.iter() {
            let case = &mut world_map.map[index.x as usize][index.y as usize];

            commands.entity(case.entity).insert(CaseNeedUpdate {});

            let to_exploit = 10;

            let storage = Storage::extracted_from(world_map, index, to_exploit);

            let _ = extractor.storage.add(storage);
        }
    }
}
