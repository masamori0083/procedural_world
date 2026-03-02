pub mod chunk;
pub mod config;
pub mod fields;
pub mod lod;
pub mod player;

use bevy::prelude::*;

use crate::world::chunk::{ChunkState, sync_chunks_system};
use crate::world::config::WorldConfig;
use crate::world::fields::FieldSampler;
use crate::world::player::{Player, mouse_look_system, player_move_system, setup_scene_system};

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        // ConfigとSamplerのseedを同一ソースで初期化し、設定のねじれを防ぐ。
        let config = WorldConfig::default();
        let sampler = FieldSampler::new(config.effective_world_seed(), config.field.clone());

        app.insert_resource(config)
            .insert_resource(sampler)
            .insert_resource(ChunkState::default())
            .add_systems(Startup, setup_scene_system)
            // 順序を固定し、移動後の位置に基づいてチャンク更新を行う。
            .add_systems(
                Update,
                (mouse_look_system, player_move_system, sync_chunks_system)
                    .chain()
                    .run_if(any_with_component::<Player>),
            );
    }
}
