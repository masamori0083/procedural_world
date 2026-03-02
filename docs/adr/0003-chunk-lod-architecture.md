# ADR 0003: チャンクと3段LOD構成

- ステータス: Accepted
- 日付: 2026-03-02

## 文脈
徒歩/走行中心の探索ゲームでは、近景品質と遠景の安定を同時に満たす必要がある。

## 決定
- NxNチャンクストリーミングを採用する。
- LODは Near / Mid / Far の3段とする。
- LOD切替はヒステリシス付き遷移で実施する。
- 境界一致規約を適用する。

## 根拠
計算負荷を抑えながら視覚的一貫性を維持できる。

## 影響
LOD距離やチャンク寸法の調整はADR更新対象になる。

## 代替案
単一LODは遠景コスト過多のため不採用。

## 未解決の課題 (Open Issues)
- OI-001: 初期暫定パラメータの確定（視界距離、LOD距離、チャンク生成予算）
  - 背景: 現在はプロトタイプ向けの暫定値で運用している。
  - 影響: 体感品質と性能評価の再現性に差が出る可能性がある。
  - 解消条件: `docs/specs/worldgen-parameters.md` と `docs/specs/performance-targets.md` の値を実測で確定する。
  - 期限/見直し時期: 次回の性能計測サイクル（MVP前）
  - 担当: worker + perf_monitor
  - 状態: Open
  - 関連: docs/specs/worldgen-parameters.md, docs/specs/performance-targets.md
