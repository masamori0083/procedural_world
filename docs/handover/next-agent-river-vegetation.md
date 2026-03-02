# 次エージェント向け引き継ぎ（川・植生フェーズ）

## 1. 現在の実装到達点
- Bevy 0.18.0で `cargo check` / `cargo test` 成功。
- NxNチャンク + 3段LOD +決定論フィールド（H/W/R）動作。
- 河川Microを導入済み:
  - 地形メッシュ生成時に `R` ベースで川床カービング。
  - Near/Midで水面メッシュを別生成。
- 植生を導入済み:
  - Nearのみ grass/tree 個体スポーン。
  - 決定論ジッター格子 + 密度/斜度/標高/川回避で配置判定。

## 2. 主な実装ファイル
- `src/world/config.rs`
  - 全パラメータの正本。
- `src/world/chunk.rs`
  - チャンク同期、地形生成、川床/水面、植生スポーン。
- `src/world/fields.rs`
  - H/W/Rサンプラ。

## 3. 重要な設計意図
- 川は「水面より地形整合」を優先。
- 植生はNearだけ個体化し、Farの負荷を抑制。
- 調整点は `WorldConfig::default()` に集中。

## 4. 未解決/改善候補（次エージェント向け）
1. 植生のメッシュを簡易キューブから実物寄り（草ブレード/樹冠）へ改善。
2. 水面境界の見た目改善（岸ブレンド、浅瀬色、法線ノイズ）。
3. 河川連続性の評価可視化（Rヒートマップ、川筋デバッグ描画）。
4. 植生レイヤーを `F/G` 場として明示的に分離し、生成順序を整理。
5. チャンク再生成コスト削減（非同期化、メッシュキャッシュ）。

## 5. まず確認すること（作業開始チェック）
- `cargo run` で歩行し、川と植生の出方を目視確認。
- `WorldConfig` の主要値を少し変え、結果が直感通り変わるか確認。
- チャンク境界で川床/水面の破綻が目立たないか確認。

## 6. 実行コマンド
- `cargo fmt`
- `cargo check`
- `cargo test`
- `cargo run`

## 7. 関連ドキュメント
- `docs/specs/parameter-map.md`
- `docs/specs/worldgen-parameters.md`
- `docs/reviews/20260302-initial-world-mvp-architecture-review.md`
- `docs/reviews/20260302-parameter-governance-architecture-review.md`
