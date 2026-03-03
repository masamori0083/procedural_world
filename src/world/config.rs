use bevy::prelude::*;

use crate::world::lod::LodLevel;

#[derive(Resource, Debug, Clone)]
pub struct WorldConfig {
    // seedとversionは決定論の根幹なので、他設定とは分離して保持する。
    pub world: WorldIdentity,
    // ストリーミングとLOD判定の設定。
    pub chunk: ChunkStreamConfig,
    // プレイヤー操作と初期位置の設定。
    pub player: PlayerConfig,
    // ライトなどシーン初期設定。
    pub scene: SceneConfig,
    // 連続場（H/W/R）生成パラメータ。
    pub field: FieldConfig,
    // 植生密度とインスタンス上限。
    pub vegetation: VegetationConfig,
    // 見た目用の色・材質・法線強度。
    pub visual: VisualConfig,
}

#[derive(Debug, Clone)]
pub struct WorldIdentity {
    pub seed: u64,
    pub version: u32,
}

#[derive(Debug, Clone)]
pub struct ChunkStreamConfig {
    // 1チャンクの一辺長（m）。
    pub chunk_size_m: f32,
    // 読み込む最遠チャンク半径（Chebyshev距離）。
    pub far_radius_chunks: i32,
    // Near範囲の半径。
    pub near_radius_chunks: i32,
    // Mid範囲の半径。
    pub mid_radius_chunks: i32,
    // LOD切替でバタつかないための緩衝幅。
    pub lod_hysteresis_chunks: i32,
}

#[derive(Debug, Clone)]
pub struct PlayerConfig {
    pub spawn_position: Vec3,
    pub look_target: Vec3,
    pub walk_speed_mps: f32,
    pub run_speed_mps: f32,
    pub look_sensitivity: f32,
    pub eye_height_m: f32,
}

#[derive(Debug, Clone)]
pub struct SceneConfig {
    pub sun_illuminance: f32,
    pub sun_position: Vec3,
}

#[derive(Debug, Clone)]
pub struct FieldConfig {
    pub height: HeightFieldConfig,
    pub moisture: MoistureFieldConfig,
    pub river: RiverFieldConfig,
    pub noise: NoiseConfig,
}

#[derive(Debug, Clone)]
pub struct HeightFieldConfig {
    pub continent_freq: f32,
    pub continent_octaves: u32,
    pub continent_gain: f32,
    pub ridge_freq: f32,
    pub ridge_octaves: u32,
    pub ridge_x_scale: f32,
    pub ridge_z_scale: f32,
    pub hills_freq: f32,
    pub hills_octaves: u32,
    pub hills_gain: f32,
    pub base_offset: f32,
    pub base_amplitude_m: f32,
    pub ridge_gain_scale: f32,
    pub ridge_amplitude_m: f32,
    pub hill_amplitude_m: f32,
}

#[derive(Debug, Clone)]
pub struct MoistureFieldConfig {
    pub humidity_freq: f32,
    pub humidity_octaves: u32,
    pub humidity_gain: f32,
    pub river_signal_freq: f32,
    pub river_signal_octaves: u32,
    pub river_signal_scale: f32,
    pub humidity_weight: f32,
    pub river_weight: f32,
    pub altitude_dryness_start_m: f32,
    pub altitude_dryness_range_m: f32,
    pub altitude_dryness_weight: f32,
}

#[derive(Debug, Clone)]
pub struct RiverFieldConfig {
    // 河川強度場 R の基本パラメータ。
    pub sample_x_scale: f32,
    pub sample_z_scale: f32,
    pub signal_freq: f32,
    pub signal_octaves: u32,
    pub signal_scale: f32,
    // Micro表現（川床カービングと水面）のパラメータ。
    pub carve_max_depth_m: f32,
    pub carve_exponent: f32,
    pub mid_lod_carve_scale: f32,
    pub water_min_strength: f32,
    pub water_surface_offset_m: f32,
}

#[derive(Debug, Clone)]
pub struct NoiseConfig {
    pub octave_seed_mul: u64,
    pub hash_mul_x: u64,
    pub hash_mul_z: u64,
    pub splitmix_add: u64,
    pub splitmix_mul_1: u64,
    pub splitmix_mul_2: u64,
}

#[derive(Debug, Clone)]
pub struct VegetationConfig {
    // MVPではNearのみ個体配置する。
    pub near_only: bool,
    pub grass: VegetationLayerConfig,
    pub tree: VegetationLayerConfig,
}

#[derive(Debug, Clone)]
pub struct VegetationLayerConfig {
    pub spacing_m: f32,
    pub jitter_ratio: f32,
    pub max_instances_per_chunk: usize,
    pub min_density: f32,
    pub max_density: f32,
    pub max_height_m: f32,
    pub max_slope: f32,
    pub min_scale: f32,
    pub max_scale: f32,
    pub river_avoidance: f32,
}

#[derive(Debug, Clone)]
pub struct VisualConfig {
    pub chunk: ChunkVisualConfig,
    pub water: WaterVisualConfig,
    pub vegetation: VegetationVisualConfig,
}

#[derive(Debug, Clone)]
pub struct ChunkVisualConfig {
    pub base_color_r: f32,
    pub base_color_g: f32,
    pub base_color_b: f32,
    pub moisture_r_gain: f32,
    pub moisture_g_gain: f32,
    pub river_b_gain: f32,
    pub roughness: f32,
    pub metallic: f32,
    pub normal_y_scale: f32,
}

#[derive(Debug, Clone)]
pub struct WaterVisualConfig {
    pub color_r: f32,
    pub color_g: f32,
    pub color_b: f32,
    pub alpha: f32,
    pub roughness: f32,
    pub metallic: f32,
}

#[derive(Debug, Clone)]
pub struct VegetationVisualConfig {
    pub grass_color: [f32; 3],
    pub tree_color: [f32; 3],
}

impl Default for WorldConfig {
    fn default() -> Self {
        Self {
            world: WorldIdentity {
                seed: 0x0D1CE5EED,
                version: 1,
            },
            chunk: ChunkStreamConfig {
                chunk_size_m: 128.0,
                far_radius_chunks: 6,
                near_radius_chunks: 2,
                mid_radius_chunks: 4,
                lod_hysteresis_chunks: 1,
            },
            player: PlayerConfig {
                spawn_position: Vec3::new(0.0, 90.0, 0.0),
                look_target: Vec3::new(1.0, 85.0, 1.0),
                walk_speed_mps: 12.0,
                run_speed_mps: 30.0,
                look_sensitivity: 0.12,
                eye_height_m: 1.7,
            },
            scene: SceneConfig {
                sun_illuminance: 18_000.0,
                sun_position: Vec3::new(250.0, 600.0, 100.0),
            },
            field: FieldConfig::default(),
            vegetation: VegetationConfig {
                near_only: true,
                grass: VegetationLayerConfig {
                    spacing_m: 4.0,
                    jitter_ratio: 0.35,
                    max_instances_per_chunk: 360,
                    min_density: 0.25,
                    max_density: 0.85,
                    max_height_m: 420.0,
                    max_slope: 0.9,
                    min_scale: 0.75,
                    max_scale: 1.25,
                    river_avoidance: 0.35,
                },
                tree: VegetationLayerConfig {
                    spacing_m: 14.0,
                    jitter_ratio: 0.30,
                    max_instances_per_chunk: 44,
                    min_density: 0.05,
                    max_density: 0.28,
                    max_height_m: 520.0,
                    max_slope: 0.6,
                    min_scale: 0.85,
                    max_scale: 1.45,
                    river_avoidance: 0.55,
                },
            },
            visual: VisualConfig {
                chunk: ChunkVisualConfig {
                    base_color_r: 0.20,
                    base_color_g: 0.45,
                    base_color_b: 0.20,
                    moisture_r_gain: 0.10,
                    moisture_g_gain: 0.35,
                    river_b_gain: 0.25,
                    roughness: 0.98,
                    metallic: 0.0,
                    normal_y_scale: 2.0,
                },
                water: WaterVisualConfig {
                    color_r: 0.05,
                    color_g: 0.27,
                    color_b: 0.42,
                    alpha: 0.72,
                    roughness: 0.10,
                    metallic: 0.0,
                },
                vegetation: VegetationVisualConfig {
                    grass_color: [0.20, 0.62, 0.24],
                    tree_color: [0.15, 0.44, 0.14],
                },
            },
        }
    }
}

impl Default for FieldConfig {
    fn default() -> Self {
        Self {
            height: HeightFieldConfig {
                continent_freq: 0.00035,
                continent_octaves: 3,
                continent_gain: 0.55,
                ridge_freq: 0.0011,
                ridge_octaves: 4,
                ridge_x_scale: 0.6,
                ridge_z_scale: 1.4,
                hills_freq: 0.004,
                hills_octaves: 4,
                hills_gain: 0.5,
                base_offset: 0.35,
                base_amplitude_m: 240.0,
                ridge_gain_scale: 1.2,
                ridge_amplitude_m: 180.0,
                hill_amplitude_m: 38.0,
            },
            moisture: MoistureFieldConfig {
                humidity_freq: 0.0016,
                humidity_octaves: 3,
                humidity_gain: 0.52,
                river_signal_freq: 0.0065,
                river_signal_octaves: 2,
                river_signal_scale: 1.2,
                humidity_weight: 0.65,
                river_weight: 0.35,
                altitude_dryness_start_m: 120.0,
                altitude_dryness_range_m: 300.0,
                altitude_dryness_weight: 0.25,
            },
            river: RiverFieldConfig {
                sample_x_scale: 0.9,
                sample_z_scale: 1.1,
                signal_freq: 0.007,
                signal_octaves: 2,
                signal_scale: 1.15,
                carve_max_depth_m: 8.0,
                carve_exponent: 2.2,
                mid_lod_carve_scale: 0.55,
                water_min_strength: 0.55,
                water_surface_offset_m: 0.45,
            },
            noise: NoiseConfig {
                octave_seed_mul: 0x9E37_79B9_7F4A_7C15,
                hash_mul_x: 0x9E37_79B9_7F4A_7C15,
                hash_mul_z: 0xC2B2_AE3D_27D4_EB4F,
                splitmix_add: 0x9E37_79B9_7F4A_7C15,
                splitmix_mul_1: 0xBF58_476D_1CE4_E5B9,
                splitmix_mul_2: 0x94D0_49BB_1331_11EB,
            },
        }
    }
}

impl WorldConfig {
    pub fn effective_world_seed(&self) -> u64 {
        // world_versionを混ぜることで、仕様変更時に旧ワールドとの差分を明示できる。
        self.world.seed ^ (self.world.version as u64).wrapping_mul(self.field.noise.octave_seed_mul)
    }

    pub fn lod_for_distance_chunks(
        &self,
        distance_chunks: i32,
        current: Option<LodLevel>,
    ) -> LodLevel {
        // 既存LODがある場合はヒステリシスを加味し、境界での頻繁な切替を抑える。
        if let Some(current_lod) = current {
            match current_lod {
                LodLevel::Near
                    if distance_chunks
                        <= self.chunk.near_radius_chunks + self.chunk.lod_hysteresis_chunks =>
                {
                    return LodLevel::Near;
                }
                LodLevel::Mid
                    if distance_chunks
                        <= self.chunk.mid_radius_chunks + self.chunk.lod_hysteresis_chunks =>
                {
                    return LodLevel::Mid;
                }
                LodLevel::Far => {}
                _ => {}
            }
        }

        if distance_chunks <= self.chunk.near_radius_chunks {
            LodLevel::Near
        } else if distance_chunks <= self.chunk.mid_radius_chunks {
            LodLevel::Mid
        } else {
            LodLevel::Far
        }
    }
}
