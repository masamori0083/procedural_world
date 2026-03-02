use bevy::prelude::*;

use crate::world::config::FieldConfig;

#[derive(Resource, Debug, Clone)]
pub struct FieldSampler {
    pub world_seed: u64,
    pub config: FieldConfig,
}

impl FieldSampler {
    pub fn new(world_seed: u64, config: FieldConfig) -> Self {
        Self { world_seed, config }
    }

    // H: 高さ場。メートル単位で返す。
    pub fn sample_height(&self, world_x: f32, world_z: f32) -> f32 {
        let p = &self.config.height;

        // 大陸マスク。低周波で海と陸の骨格を作る。
        let continent = self.fbm(
            world_x,
            world_z,
            p.continent_freq,
            p.continent_octaves,
            p.continent_gain,
        );

        // 山脈帯。やや異方性を入れて長い地形変化を作る。
        let ridge = self.ridge_noise(
            world_x * p.ridge_x_scale,
            world_z * p.ridge_z_scale,
            p.ridge_freq,
            p.ridge_octaves,
        );

        // 中周波の丘陵感。
        let hills = self.fbm(
            world_x,
            world_z,
            p.hills_freq,
            p.hills_octaves,
            p.hills_gain,
        );

        // 高度の基盤。
        let base = (continent - p.base_offset) * p.base_amplitude_m;

        // 山脈は大陸側で強く出す。
        let ridge_gain = (continent * p.ridge_gain_scale).clamp(0.0, 1.0);
        let ridge_m = ridge * p.ridge_amplitude_m * ridge_gain;

        // 丘陵は全域に弱く入れる。
        let hill_m = hills * p.hill_amplitude_m;

        base + ridge_m + hill_m
    }

    // W: 湿り気場。0..1に正規化して返す。
    pub fn sample_moisture(&self, world_x: f32, world_z: f32) -> f32 {
        let p = &self.config.moisture;

        // 中〜低周波の湿り気ベース。
        let humidity = self.fbm(
            world_x,
            world_z,
            p.humidity_freq,
            p.humidity_octaves,
            p.humidity_gain,
        );

        // 河川らしさの簡易信号。川に近いほど値が上がるように寄せる。
        let river_signal = 1.0
            - (self.ridge_noise(
                world_x,
                world_z,
                p.river_signal_freq,
                p.river_signal_octaves,
            ) * p.river_signal_scale)
                .min(1.0);

        // 高地ほど乾きやすい簡易補正。
        let height = self.sample_height(world_x, world_z);
        let altitude_dryness =
            ((height - p.altitude_dryness_start_m) / p.altitude_dryness_range_m).clamp(0.0, 1.0);

        (humidity * p.humidity_weight + river_signal * p.river_weight
            - altitude_dryness * p.altitude_dryness_weight)
            .clamp(0.0, 1.0)
    }

    // 川候補強度の簡易信号。今は可視化用途を想定。
    pub fn sample_river_strength(&self, world_x: f32, world_z: f32) -> f32 {
        let p = &self.config.river;
        let mask = self.ridge_noise(
            world_x * p.sample_x_scale,
            world_z * p.sample_z_scale,
            p.signal_freq,
            p.signal_octaves,
        );
        (1.0 - mask * p.signal_scale).clamp(0.0, 1.0)
    }

    fn fbm(&self, x: f32, z: f32, base_freq: f32, octaves: u32, gain: f32) -> f32 {
        let mut amplitude = 1.0;
        let mut frequency = base_freq;
        let mut total = 0.0;
        let mut norm = 0.0;

        for octave in 0..octaves {
            // オクターブごとにシードを分離し、周波数帯の相関を下げる。
            let octave_seed = self.world_seed
                ^ (octave as u64 + 1).wrapping_mul(self.config.noise.octave_seed_mul);
            let v = value_noise_2d(&self.config, octave_seed, x * frequency, z * frequency);
            total += v * amplitude;
            norm += amplitude;
            amplitude *= gain;
            frequency *= 2.0;
        }

        if norm == 0.0 { 0.0 } else { total / norm }
    }

    fn ridge_noise(&self, x: f32, z: f32, base_freq: f32, octaves: u32) -> f32 {
        // Ridgeは abs() で谷を作り、1.0 - abs() で稜線成分を強める。
        let v = self.fbm(x, z, base_freq, octaves, 0.5);
        1.0 - (2.0 * v - 1.0).abs()
    }
}

fn value_noise_2d(config: &FieldConfig, seed: u64, x: f32, z: f32) -> f32 {
    let x0 = x.floor() as i64;
    let z0 = z.floor() as i64;
    let x1 = x0 + 1;
    let z1 = z0 + 1;

    let tx = x - x0 as f32;
    let tz = z - z0 as f32;

    let v00 = random_01_from_grid(config, seed, x0, z0);
    let v10 = random_01_from_grid(config, seed, x1, z0);
    let v01 = random_01_from_grid(config, seed, x0, z1);
    let v11 = random_01_from_grid(config, seed, x1, z1);

    let sx = smoothstep(tx);
    let sz = smoothstep(tz);

    let a = lerp(v00, v10, sx);
    let b = lerp(v01, v11, sx);
    lerp(a, b, sz)
}

fn random_01_from_grid(config: &FieldConfig, seed: u64, x: i64, z: i64) -> f32 {
    // 座標ごとの乱数を決定論で生成する。
    let mut h = seed;
    h ^= (x as u64).wrapping_mul(config.noise.hash_mul_x);
    h ^= (z as u64).wrapping_mul(config.noise.hash_mul_z);
    h = splitmix64(config, h);

    // 上位53bitを使って [0,1) に正規化。
    let mantissa = (h >> 11) as f64;
    (mantissa * (1.0 / ((1u64 << 53) as f64))) as f32
}

fn splitmix64(config: &FieldConfig, mut x: u64) -> u64 {
    x = x.wrapping_add(config.noise.splitmix_add);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(config.noise.splitmix_mul_1);
    z = (z ^ (z >> 27)).wrapping_mul(config.noise.splitmix_mul_2);
    z ^ (z >> 31)
}

fn smoothstep(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[cfg(test)]
mod tests {
    use super::FieldSampler;
    use crate::world::config::FieldConfig;

    #[test]
    fn same_input_is_deterministic() {
        let sampler = FieldSampler::new(123_456_789, FieldConfig::default());
        let h1 = sampler.sample_height(10.5, -42.25);
        let h2 = sampler.sample_height(10.5, -42.25);
        let w1 = sampler.sample_moisture(10.5, -42.25);
        let w2 = sampler.sample_moisture(10.5, -42.25);
        assert_eq!(h1, h2);
        assert_eq!(w1, w2);
    }

    #[test]
    fn seed_changes_output() {
        let a = FieldSampler::new(1, FieldConfig::default());
        let b = FieldSampler::new(2, FieldConfig::default());
        let ha = a.sample_height(120.0, 300.0);
        let hb = b.sample_height(120.0, 300.0);
        assert_ne!(ha, hb);
    }
}
