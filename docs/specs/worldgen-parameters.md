# ワールド生成パラメータ（初期値）

この文書は概要です。詳細な実装上の対応は [parameter-map.md](/Users/masahiromorino/Documents/tmp/procedural_world/docs/specs/parameter-map.md) を参照してください。  
**最終的な正本は `src/world/config.rs` の `WorldConfig::default()` です。**

## シード
- `world.seed`: ワールド全体の固定シード
- `world.version`: 生成仕様バージョン

## チャンク
- `chunk.chunk_size_m`: 128m
- `chunk.far_radius_chunks`: 6（有効グリッドは13x13）
- `chunk.near_radius_chunks`: 2
- `chunk.mid_radius_chunks`: 4
- `chunk.lod_hysteresis_chunks`: 1

## LOD距離（チャンク半径ベース、暫定）
- Near: 0..2 chunks
- Mid: 3..4 chunks
- Far: 5..6 chunks

## 場の定義
- `H`: 高さ（m）
- `W`: 湿り気（0..1）
- `R`: 川強度（0..1）
- `F`: 森密度（0..1, 今後拡張）
- `G`: 草密度（0..1, 今後拡張）

## ノイズ合成規約
- 低周波: 大陸・海の骨格
- 中周波: 丘陵・谷の表情
- 高周波: LOD0のみ

## 河川（実装済み）
- Macro: `R(x,z)` 強度場
- Micro: 川床カービング + 水面メッシュ（Near/Mid）
- 主パラメータ: `carve_max_depth_m`, `water_min_strength`, `water_surface_offset_m`

## 植生（実装済み）
- Far: 個体なし（面表現のみ）
- Near: grass/tree を決定論ジッター格子で配置
- 主パラメータ: `spacing_m`, `max_instances_per_chunk`, `min_density/max_density`
