mod world;

use bevy::prelude::*;
use world::WorldPlugin;

fn main() {
    App::new()
        // 学習時に地形の輪郭を把握しやすくする背景色。
        .insert_resource(ClearColor(Color::srgb(0.58, 0.74, 0.92)))
        .add_plugins(DefaultPlugins)
        .add_plugins(WorldPlugin)
        .run();
}
