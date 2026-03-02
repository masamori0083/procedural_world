# パラメータ対応表（実装参照用）

この文書は「どこを触れば何が変わるか」を最短で確認するための索引です。  
**単一の正本は `src/world/config.rs` の `WorldConfig::default()`** です。

## 1. ワールド識別
- `WorldConfig.world.seed`
  - 影響: ワールド全体の生成結果（同値なら再現）
- `WorldConfig.world.version`
  - 影響: 仕様変更時に旧生成との差分を意図的に作る

## 2. チャンク/LOD
- `WorldConfig.chunk.chunk_size_m`
  - 影響: 1チャンクの実サイズ
- `WorldConfig.chunk.far_radius_chunks`
  - 影響: 読み込み範囲（`active_grid = 2*far+1`）
- `WorldConfig.chunk.near_radius_chunks`
  - 影響: Near LODの半径
- `WorldConfig.chunk.mid_radius_chunks`
  - 影響: Mid LODの半径
- `WorldConfig.chunk.lod_hysteresis_chunks`
  - 影響: LOD切替のバタつき抑制

## 3. プレイヤー操作
- `WorldConfig.player.spawn_position`
  - 影響: 初期出現位置
- `WorldConfig.player.look_target`
  - 影響: 初期注視点
- `WorldConfig.player.walk_speed_mps`
  - 影響: 通常移動速度
- `WorldConfig.player.run_speed_mps`
  - 影響: 走行速度
- `WorldConfig.player.look_sensitivity`
  - 影響: マウス視点回転感度

## 4. シーン初期値
- `WorldConfig.scene.sun_illuminance`
  - 影響: 平行光の明るさ
- `WorldConfig.scene.sun_position`
  - 影響: 光源方向（陰影見え方）

## 5. 地形フィールド H
- `WorldConfig.field.height.continent_*`
  - 影響: 大陸/海の骨格（低周波）
- `WorldConfig.field.height.ridge_*`
  - 影響: 山脈帯の向き・強さ
- `WorldConfig.field.height.hills_*`
  - 影響: 丘陵の細かさ
- `WorldConfig.field.height.base_offset`
  - 影響: 海面寄りか高地寄りか
- `WorldConfig.field.height.*_amplitude_m`
  - 影響: 標高変化量

## 6. 湿り気フィールド W
- `WorldConfig.field.moisture.humidity_*`
  - 影響: 湿潤分布のベース
- `WorldConfig.field.moisture.river_signal_*`
  - 影響: 河川近傍の湿り気強調
- `WorldConfig.field.moisture.humidity_weight`
- `WorldConfig.field.moisture.river_weight`
  - 影響: 湿潤ベースと川寄与の混合比
- `WorldConfig.field.moisture.altitude_dryness_*`
  - 影響: 高地乾燥補正

## 7. 河川強度フィールド R（Macro）
- `WorldConfig.field.river.sample_x_scale`
- `WorldConfig.field.river.sample_z_scale`
  - 影響: 河川筋の方向性
- `WorldConfig.field.river.signal_freq`
- `WorldConfig.field.river.signal_octaves`
- `WorldConfig.field.river.signal_scale`
  - 影響: 川候補の密度と強さ

## 8. 河川Micro（川床/水面）
- `WorldConfig.field.river.carve_max_depth_m`
  - 影響: 川床の掘り込み深さ
- `WorldConfig.field.river.carve_exponent`
  - 影響: 川芯と岸の掘り分けカーブ
- `WorldConfig.field.river.mid_lod_carve_scale`
  - 影響: Midでの掘り込み強度
- `WorldConfig.field.river.water_min_strength`
  - 影響: 水面を張る最小川強度
- `WorldConfig.field.river.water_surface_offset_m`
  - 影響: 川床からの水面高さオフセット

## 9. 植生（Near個体）
- `WorldConfig.vegetation.near_only`
  - 影響: Near限定で個体スポーンするか
- `WorldConfig.vegetation.grass.*`
  - 影響: 草の間隔、密度、上限、標高/斜度条件
- `WorldConfig.vegetation.tree.*`
  - 影響: 木の間隔、密度、上限、標高/斜度条件

## 10. 決定論ノイズ内部定数
- `WorldConfig.field.noise.*`
  - 影響: ハッシュ混合とオクターブ分離
  - 注意: 原則変更しない。変更時はADR更新対象。

## 11. 見た目（材質/色）
- `WorldConfig.visual.chunk.*`
  - 影響: 地表色、ラフネス、法線の立ち上がり
- `WorldConfig.visual.water.*`
  - 影響: 水面色、透明度、質感
- `WorldConfig.visual.vegetation.*`
  - 影響: 草・木の色

## 12. 実装参照先
- 設定定義: `src/world/config.rs`
- 反映先（地形/川/植生）: `src/world/chunk.rs`
- 反映先（場）: `src/world/fields.rs`
- 反映先（移動）: `src/world/player.rs`
- 引き継ぎ: `docs/handover/next-agent-river-vegetation.md`
