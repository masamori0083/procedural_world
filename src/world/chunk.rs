use std::collections::{BTreeMap, BTreeSet};

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use crate::world::config::{NoiseConfig, VegetationLayerConfig, WorldConfig};
use crate::world::fields::FieldSampler;
use crate::world::lod::LodLevel;
use crate::world::player::Player;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ChunkTag {
    pub coord: ChunkCoord,
    pub lod: LodLevel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ChunkCoord {
    pub x: i32,
    pub z: i32,
}

#[derive(Resource, Default)]
pub struct ChunkState {
    // 反復順を安定させ、デバッグ時の差分追跡をしやすくするためBTreeMapを採用。
    pub loaded: BTreeMap<ChunkCoord, LoadedChunk>,
}

#[derive(Debug, Clone)]
pub struct LoadedChunk {
    pub entities: Vec<Entity>,
    pub lod: LodLevel,
}

pub fn sync_chunks_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    config: Res<WorldConfig>,
    sampler: Res<FieldSampler>,
    mut state: ResMut<ChunkState>,
    player_query: Query<&Transform, With<Player>>,
) {
    let Ok(player_tf) = player_query.single() else {
        return;
    };

    let center = world_to_chunk(player_tf.translation, config.chunk.chunk_size_m);
    let mut needed: BTreeSet<(ChunkCoord, LodLevel)> = BTreeSet::new();

    // プレイヤー周辺の必要チャンクとLODを計算。
    for dz in -config.chunk.far_radius_chunks..=config.chunk.far_radius_chunks {
        for dx in -config.chunk.far_radius_chunks..=config.chunk.far_radius_chunks {
            let coord = ChunkCoord {
                x: center.x + dx,
                z: center.z + dz,
            };

            // Chebyshev距離で正方形ロード範囲を扱う。
            let dist = dx.abs().max(dz.abs());
            let current_lod = state.loaded.get(&coord).map(|c| c.lod);
            let lod = config.lod_for_distance_chunks(dist, current_lod);
            needed.insert((coord, lod));
        }
    }

    // 範囲外チャンクを解放。
    let currently_loaded: Vec<ChunkCoord> = state.loaded.keys().copied().collect();
    for coord in currently_loaded {
        let keep = needed
            .iter()
            .any(|(needed_coord, _)| *needed_coord == coord);
        if !keep && let Some(loaded) = state.loaded.remove(&coord) {
            despawn_chunk_entities(&mut commands, &loaded.entities);
        }
    }

    // 新規チャンク作成、またはLOD変更時の再作成。
    for (coord, required_lod) in needed {
        match state.loaded.get(&coord) {
            Some(loaded) if loaded.lod == required_lod => {
                // 既に必要LODでロード済み。
            }
            Some(loaded) => {
                despawn_chunk_entities(&mut commands, &loaded.entities);
                let entities = spawn_chunk_entities(
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    &config,
                    &sampler,
                    coord,
                    required_lod,
                );
                state.loaded.insert(
                    coord,
                    LoadedChunk {
                        entities,
                        lod: required_lod,
                    },
                );
            }
            None => {
                let entities = spawn_chunk_entities(
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    &config,
                    &sampler,
                    coord,
                    required_lod,
                );
                state.loaded.insert(
                    coord,
                    LoadedChunk {
                        entities,
                        lod: required_lod,
                    },
                );
            }
        }
    }
}

fn despawn_chunk_entities(commands: &mut Commands, entities: &[Entity]) {
    for entity in entities {
        commands.entity(*entity).despawn();
    }
}

fn world_to_chunk(world_pos: Vec3, chunk_size_m: f32) -> ChunkCoord {
    ChunkCoord {
        x: (world_pos.x / chunk_size_m).floor() as i32,
        z: (world_pos.z / chunk_size_m).floor() as i32,
    }
}

fn spawn_chunk_entities(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    config: &WorldConfig,
    sampler: &FieldSampler,
    coord: ChunkCoord,
    lod: LodLevel,
) -> Vec<Entity> {
    let mut entities = Vec::new();

    let terrain = spawn_terrain_entity(commands, meshes, materials, config, sampler, coord, lod);
    entities.push(terrain);

    if let Some(water) =
        spawn_water_entity(commands, meshes, materials, config, sampler, coord, lod)
    {
        entities.push(water);
    }

    if !config.vegetation.near_only || lod == LodLevel::Near {
        spawn_vegetation_entities(
            &mut entities,
            commands,
            meshes,
            materials,
            config,
            sampler,
            coord,
            lod,
        );
    }

    entities
}

fn spawn_terrain_entity(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    config: &WorldConfig,
    sampler: &FieldSampler,
    coord: ChunkCoord,
    lod: LodLevel,
) -> Entity {
    let mesh = generate_chunk_mesh(config, sampler, coord, lod);
    let mesh_handle = meshes.add(mesh);

    // チャンク中心の湿り気で色を軽く変え、場の確認をしやすくする。
    let center_x = (coord.x as f32 + 0.5) * config.chunk.chunk_size_m;
    let center_z = (coord.z as f32 + 0.5) * config.chunk.chunk_size_m;
    let moisture = sampler.sample_moisture(center_x, center_z);
    let river = sampler.sample_river_strength(center_x, center_z);

    let color = &config.visual.chunk;
    let base_color = Color::srgb(
        color.base_color_r + moisture * color.moisture_r_gain,
        color.base_color_g + moisture * color.moisture_g_gain,
        color.base_color_b + river * color.river_b_gain,
    );

    let material = materials.add(StandardMaterial {
        base_color,
        perceptual_roughness: color.roughness,
        metallic: color.metallic,
        ..Default::default()
    });

    commands
        .spawn((
            Mesh3d(mesh_handle),
            MeshMaterial3d(material),
            ChunkTag { coord, lod },
            Name::new(format!("terrain_{}_{}_{:?}", coord.x, coord.z, lod)),
        ))
        .id()
}

fn spawn_water_entity(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    config: &WorldConfig,
    sampler: &FieldSampler,
    coord: ChunkCoord,
    lod: LodLevel,
) -> Option<Entity> {
    // Farは水面を省略し、Near/Midのみ表示する。
    if lod == LodLevel::Far {
        return None;
    }

    let mesh = generate_water_mesh(config, sampler, coord, lod)?;
    let water = &config.visual.water;

    let material = materials.add(StandardMaterial {
        base_color: Color::srgba(water.color_r, water.color_g, water.color_b, water.alpha),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: water.roughness,
        metallic: water.metallic,
        ..Default::default()
    });

    let entity = commands
        .spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(material),
            ChunkTag { coord, lod },
            Name::new(format!("water_{}_{}_{:?}", coord.x, coord.z, lod)),
        ))
        .id();

    Some(entity)
}

#[allow(clippy::too_many_arguments)]
fn spawn_vegetation_entities(
    out_entities: &mut Vec<Entity>,
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    config: &WorldConfig,
    sampler: &FieldSampler,
    coord: ChunkCoord,
    lod: LodLevel,
) {
    if lod != LodLevel::Near {
        return;
    }

    let veg_color = &config.visual.vegetation;
    let grass_mesh = meshes.add(Cuboid::new(0.22, 0.70, 0.22));
    let tree_mesh = meshes.add(Cuboid::new(0.95, 4.10, 0.95));

    let grass_material = materials.add(StandardMaterial {
        base_color: Color::srgb(
            veg_color.grass_color[0],
            veg_color.grass_color[1],
            veg_color.grass_color[2],
        ),
        perceptual_roughness: 0.90,
        metallic: 0.0,
        ..Default::default()
    });

    let tree_material = materials.add(StandardMaterial {
        base_color: Color::srgb(
            veg_color.tree_color[0],
            veg_color.tree_color[1],
            veg_color.tree_color[2],
        ),
        perceptual_roughness: 0.95,
        metallic: 0.0,
        ..Default::default()
    });

    spawn_vegetation_layer(
        out_entities,
        commands,
        config,
        sampler,
        coord,
        lod,
        &config.vegetation.grass,
        grass_mesh,
        grass_material,
        0xA1A1_0101,
    );

    spawn_vegetation_layer(
        out_entities,
        commands,
        config,
        sampler,
        coord,
        lod,
        &config.vegetation.tree,
        tree_mesh,
        tree_material,
        0xB2B2_0202,
    );
}

#[allow(clippy::too_many_arguments)]
fn spawn_vegetation_layer(
    out_entities: &mut Vec<Entity>,
    commands: &mut Commands,
    config: &WorldConfig,
    sampler: &FieldSampler,
    coord: ChunkCoord,
    lod: LodLevel,
    layer: &VegetationLayerConfig,
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    salt: u64,
) {
    let chunk_size = config.chunk.chunk_size_m;
    let origin_x = coord.x as f32 * chunk_size;
    let origin_z = coord.z as f32 * chunk_size;

    let grid_count = (chunk_size / layer.spacing_m).floor() as i32;
    let jitter = layer.spacing_m * layer.jitter_ratio;

    let mut spawned = 0usize;

    for gz in 0..grid_count {
        for gx in 0..grid_count {
            if spawned >= layer.max_instances_per_chunk {
                return;
            }

            let cell_x = origin_x + (gx as f32 + 0.5) * layer.spacing_m;
            let cell_z = origin_z + (gz as f32 + 0.5) * layer.spacing_m;

            let jitter_x = rand_signed_01(config, sampler, coord, gx, gz, salt ^ 0x11) * jitter;
            let jitter_z = rand_signed_01(config, sampler, coord, gx, gz, salt ^ 0x22) * jitter;

            let world_x = (cell_x + jitter_x).clamp(origin_x, origin_x + chunk_size);
            let world_z = (cell_z + jitter_z).clamp(origin_z, origin_z + chunk_size);

            let (height, river_strength) =
                sample_terrain_height_and_river(config, sampler, lod, world_x, world_z);
            let moisture = sampler.sample_moisture(world_x, world_z);
            let slope = sample_slope(config, sampler, lod, world_x, world_z, 2.0);

            if height > layer.max_height_m || slope > layer.max_slope {
                continue;
            }

            let density = layer.min_density + (layer.max_density - layer.min_density) * moisture;
            let slope_factor = 1.0 - (slope / layer.max_slope).clamp(0.0, 1.0);
            let river_factor = 1.0 - (river_strength * layer.river_avoidance).clamp(0.0, 1.0);
            let spawn_prob = (density * slope_factor * river_factor).clamp(0.0, 1.0);

            let roll = rand_01(config, sampler, coord, gx, gz, salt ^ 0x33);
            if roll > spawn_prob {
                continue;
            }

            let scale_t = rand_01(config, sampler, coord, gx, gz, salt ^ 0x44);
            let scale = layer.min_scale + (layer.max_scale - layer.min_scale) * scale_t;

            let entity = commands
                .spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(material.clone()),
                    Transform::from_xyz(world_x, height + 0.5 * scale, world_z)
                        .with_scale(Vec3::splat(scale)),
                    ChunkTag { coord, lod },
                ))
                .id();

            out_entities.push(entity);
            spawned += 1;
        }
    }
}

fn generate_chunk_mesh(
    config: &WorldConfig,
    sampler: &FieldSampler,
    coord: ChunkCoord,
    lod: LodLevel,
) -> Mesh {
    let side = lod.vertices_per_side();
    let side_usize = side as usize;

    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(side_usize * side_usize);
    let mut normals: Vec<[f32; 3]> = Vec::with_capacity(side_usize * side_usize);
    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(side_usize * side_usize);
    let mut indices: Vec<u32> = Vec::with_capacity((side_usize - 1) * (side_usize - 1) * 6);

    let cell_count = (side - 1) as f32;
    let step = config.chunk.chunk_size_m / cell_count;

    let chunk_origin_x = coord.x as f32 * config.chunk.chunk_size_m;
    let chunk_origin_z = coord.z as f32 * config.chunk.chunk_size_m;

    for z in 0..side {
        for x in 0..side {
            let local_x = x as f32 * step;
            let local_z = z as f32 * step;
            let world_x = chunk_origin_x + local_x;
            let world_z = chunk_origin_z + local_z;

            let (height, _) =
                sample_terrain_height_and_river(config, sampler, lod, world_x, world_z);

            positions.push([world_x, height, world_z]);
            uvs.push([x as f32 / cell_count, z as f32 / cell_count]);

            // 法線は中心差分で近似し、近傍サンプルで滑らかさを保つ。
            let h_l =
                sample_terrain_height_and_river(config, sampler, lod, world_x - step, world_z).0;
            let h_r =
                sample_terrain_height_and_river(config, sampler, lod, world_x + step, world_z).0;
            let h_d =
                sample_terrain_height_and_river(config, sampler, lod, world_x, world_z - step).0;
            let h_u =
                sample_terrain_height_and_river(config, sampler, lod, world_x, world_z + step).0;

            let normal = Vec3::new(
                -(h_r - h_l),
                config.visual.chunk.normal_y_scale * step,
                -(h_u - h_d),
            )
            .normalize_or_zero();
            normals.push(normal.to_array());
        }
    }

    for z in 0..(side - 1) {
        for x in 0..(side - 1) {
            let i0 = z * side + x;
            let i1 = i0 + 1;
            let i2 = i0 + side;
            let i3 = i2 + 1;

            // 2三角形で1セルを構成する。
            indices.extend_from_slice(&[i0, i2, i1, i1, i2, i3]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn generate_water_mesh(
    config: &WorldConfig,
    sampler: &FieldSampler,
    coord: ChunkCoord,
    lod: LodLevel,
) -> Option<Mesh> {
    let side = match lod {
        LodLevel::Near => 33,
        LodLevel::Mid => 17,
        LodLevel::Far => return None,
    };

    let side_usize = side as usize;
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(side_usize * side_usize);
    let mut normals: Vec<[f32; 3]> = vec![[0.0, 1.0, 0.0]; side_usize * side_usize];
    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(side_usize * side_usize);
    let mut strengths: Vec<f32> = Vec::with_capacity(side_usize * side_usize);
    let mut indices: Vec<u32> = Vec::with_capacity((side_usize - 1) * (side_usize - 1) * 6);

    let cell_count = (side - 1) as f32;
    let step = config.chunk.chunk_size_m / cell_count;
    let origin_x = coord.x as f32 * config.chunk.chunk_size_m;
    let origin_z = coord.z as f32 * config.chunk.chunk_size_m;

    for z in 0..side {
        for x in 0..side {
            let world_x = origin_x + x as f32 * step;
            let world_z = origin_z + z as f32 * step;

            let (terrain_h, river_strength) =
                sample_terrain_height_and_river(config, sampler, lod, world_x, world_z);
            let water_h = terrain_h + config.field.river.water_surface_offset_m;

            positions.push([world_x, water_h, world_z]);
            strengths.push(river_strength);
            uvs.push([x as f32 / cell_count, z as f32 / cell_count]);
        }
    }

    for z in 0..(side - 1) {
        for x in 0..(side - 1) {
            let i0 = (z * side + x) as usize;
            let i1 = i0 + 1;
            let i2 = i0 + side as usize;
            let i3 = i2 + 1;

            let avg_strength =
                (strengths[i0] + strengths[i1] + strengths[i2] + strengths[i3]) * 0.25;
            if avg_strength < config.field.river.water_min_strength {
                continue;
            }

            let i0_u32 = i0 as u32;
            let i1_u32 = i1 as u32;
            let i2_u32 = i2 as u32;
            let i3_u32 = i3 as u32;
            indices.extend_from_slice(&[i0_u32, i2_u32, i1_u32, i1_u32, i2_u32, i3_u32]);
        }
    }

    if indices.is_empty() {
        return None;
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, std::mem::take(&mut normals));
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));

    Some(mesh)
}

fn sample_terrain_height_and_river(
    config: &WorldConfig,
    sampler: &FieldSampler,
    lod: LodLevel,
    world_x: f32,
    world_z: f32,
) -> (f32, f32) {
    let base_height = sampler.sample_height(world_x, world_z);
    let river_strength = sampler.sample_river_strength(world_x, world_z);
    let carve = river_carve_depth(config, lod, river_strength);
    (base_height - carve, river_strength)
}

fn river_carve_depth(config: &WorldConfig, lod: LodLevel, river_strength: f32) -> f32 {
    let river = &config.field.river;
    let lod_scale = match lod {
        LodLevel::Near => 1.0,
        LodLevel::Mid => river.mid_lod_carve_scale,
        LodLevel::Far => 0.0,
    };

    if lod_scale <= 0.0 {
        return 0.0;
    }

    river_strength.powf(river.carve_exponent) * river.carve_max_depth_m * lod_scale
}

fn sample_slope(
    config: &WorldConfig,
    sampler: &FieldSampler,
    lod: LodLevel,
    world_x: f32,
    world_z: f32,
    step: f32,
) -> f32 {
    let h_l = sample_terrain_height_and_river(config, sampler, lod, world_x - step, world_z).0;
    let h_r = sample_terrain_height_and_river(config, sampler, lod, world_x + step, world_z).0;
    let h_d = sample_terrain_height_and_river(config, sampler, lod, world_x, world_z - step).0;
    let h_u = sample_terrain_height_and_river(config, sampler, lod, world_x, world_z + step).0;

    ((h_r - h_l).abs() + (h_u - h_d).abs()) / (4.0 * step)
}

fn rand_01(
    config: &WorldConfig,
    sampler: &FieldSampler,
    coord: ChunkCoord,
    gx: i32,
    gz: i32,
    salt: u64,
) -> f32 {
    let noise = &config.field.noise;
    let ix = ((coord.x as i64) << 24) ^ gx as i64;
    let iz = ((coord.z as i64) << 24) ^ gz as i64;

    let mut h = sampler.world_seed ^ salt;
    h ^= (ix as u64).wrapping_mul(noise.hash_mul_x);
    h ^= (iz as u64).wrapping_mul(noise.hash_mul_z);
    h = splitmix64(noise, h);

    let mantissa = (h >> 11) as f64;
    (mantissa * (1.0 / ((1u64 << 53) as f64))) as f32
}

fn rand_signed_01(
    config: &WorldConfig,
    sampler: &FieldSampler,
    coord: ChunkCoord,
    gx: i32,
    gz: i32,
    salt: u64,
) -> f32 {
    rand_01(config, sampler, coord, gx, gz, salt) * 2.0 - 1.0
}

fn splitmix64(noise: &NoiseConfig, mut x: u64) -> u64 {
    x = x.wrapping_add(noise.splitmix_add);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(noise.splitmix_mul_1);
    z = (z ^ (z >> 27)).wrapping_mul(noise.splitmix_mul_2);
    z ^ (z >> 31)
}
