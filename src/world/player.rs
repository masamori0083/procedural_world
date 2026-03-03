use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;

use crate::world::config::WorldConfig;
use crate::world::fields::FieldSampler;

#[derive(Component)]
pub struct Player;

pub fn setup_scene_system(
    mut commands: Commands,
    config: Res<WorldConfig>,
    sampler: Res<FieldSampler>,
) {
    // 地形観察用の平行光。影はMVP段階では無効化して負荷を抑える。
    commands.spawn((
        DirectionalLight {
            illuminance: config.scene.sun_illuminance,
            shadows_enabled: false,
            ..Default::default()
        },
        Transform::from_translation(config.scene.sun_position).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // プレイヤー兼カメラ。地中スポーンを防ぐため、初期座標の地形高を参照してYを補正する。
    let base_spawn = config.player.spawn_position;
    let ground_height = sample_ground_height(&config, &sampler, base_spawn.x, base_spawn.z);
    let spawn_position = Vec3::new(
        base_spawn.x,
        base_spawn.y.max(ground_height + config.player.eye_height_m),
        base_spawn.z,
    );

    // 初期視線は水平方向を優先し、起動時に地面を見下ろしすぎないようにする。
    let look_offset = config.player.look_target - base_spawn;
    let horizontal_look_offset = Vec3::new(look_offset.x, 0.0, look_offset.z);
    let look_target = if horizontal_look_offset.length_squared() > f32::EPSILON {
        spawn_position + horizontal_look_offset
    } else {
        spawn_position + Vec3::new(1.0, 0.0, 1.0)
    };

    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(spawn_position).looking_at(look_target, Vec3::Y),
        Player,
    ));
}

pub fn player_move_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    config: Res<WorldConfig>,
    sampler: Res<FieldSampler>,
    mut query: Query<&mut Transform, With<Player>>,
) {
    let Ok(mut transform) = query.single_mut() else {
        return;
    };

    let mut input_axis = Vec3::ZERO;

    // 前後移動。
    if keyboard.pressed(KeyCode::KeyW) {
        input_axis.z += 1.0;
    }
    if keyboard.pressed(KeyCode::KeyS) {
        input_axis.z -= 1.0;
    }

    // 左右移動。
    if keyboard.pressed(KeyCode::KeyA) {
        input_axis.x -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyD) {
        input_axis.x += 1.0;
    }

    // 水平移動のみを許可し、視線の上下で速度方向が歪まないようにする。
    let forward = transform.forward();
    let flat_forward = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
    let right = transform.right();
    let flat_right = Vec3::new(right.x, 0.0, right.z).normalize_or_zero();

    let movement_dir =
        (flat_forward * input_axis.z + flat_right * input_axis.x).normalize_or_zero();
    let speed = if keyboard.pressed(KeyCode::ShiftLeft) {
        config.player.run_speed_mps
    } else {
        config.player.walk_speed_mps
    };

    transform.translation += movement_dir * speed * time.delta_secs();

    // 移動後の足元地形高に視点高さを足してYを固定し、地形追従する。
    let ground_height = sample_ground_height(
        &config,
        &sampler,
        transform.translation.x,
        transform.translation.z,
    );
    transform.translation.y = ground_height + config.player.eye_height_m;
}

pub fn mouse_look_system(
    mouse_motion: Res<AccumulatedMouseMotion>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    config: Res<WorldConfig>,
    mut query: Query<&mut Transform, With<Player>>,
) {
    let Ok(mut transform) = query.single_mut() else {
        return;
    };

    // 右クリック中のみ視点回転を有効にする。
    if !mouse_buttons.pressed(MouseButton::Right) {
        return;
    }

    // フレーム内に集約されたマウス移動量を使う。
    let delta = mouse_motion.delta;
    if delta == Vec2::ZERO {
        return;
    }

    // yawはワールドY軸、pitchはローカルX軸で回す。
    let yaw = Quat::from_rotation_y(-delta.x * config.player.look_sensitivity * 0.01);
    let pitch = Quat::from_rotation_x(-delta.y * config.player.look_sensitivity * 0.01);

    transform.rotation = yaw * transform.rotation;
    transform.rotation *= pitch;
}

fn sample_ground_height(
    config: &WorldConfig,
    sampler: &FieldSampler,
    world_x: f32,
    world_z: f32,
) -> f32 {
    let base_height = sampler.sample_height(world_x, world_z);
    let river_strength = sampler.sample_river_strength(world_x, world_z);
    let river = &config.field.river;
    let carve = river_strength.powf(river.carve_exponent) * river.carve_max_depth_m;
    base_height - carve
}
