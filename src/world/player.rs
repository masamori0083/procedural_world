use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;

use crate::world::config::WorldConfig;

#[derive(Component)]
pub struct Player;

pub fn setup_scene_system(mut commands: Commands, config: Res<WorldConfig>) {
    // 地形観察用の平行光。影はMVP段階では無効化して負荷を抑える。
    commands.spawn((
        DirectionalLight {
            illuminance: config.scene.sun_illuminance,
            shadows_enabled: false,
            ..Default::default()
        },
        Transform::from_translation(config.scene.sun_position).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // プレイヤー兼カメラ。初期位置と注視点はWorldConfigで調整する。
    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(config.player.spawn_position)
            .looking_at(config.player.look_target, Vec3::Y),
        Player,
    ));
}

pub fn player_move_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    config: Res<WorldConfig>,
    mut query: Query<&mut Transform, With<Player>>,
) {
    let Ok(mut transform) = query.single_mut() else {
        return;
    };

    let mut input_axis = Vec3::ZERO;

    // 前後移動。
    if keyboard.pressed(KeyCode::KeyW) {
        input_axis.z -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyS) {
        input_axis.z += 1.0;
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
}

pub fn mouse_look_system(
    mouse_motion: Res<AccumulatedMouseMotion>,
    config: Res<WorldConfig>,
    mut query: Query<&mut Transform, With<Player>>,
) {
    let Ok(mut transform) = query.single_mut() else {
        return;
    };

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
