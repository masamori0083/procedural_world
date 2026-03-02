# ADR 0005: 植生LODとインスタンシング

- ステータス: Accepted
- 日付: 2026-03-02

## 文脈
草木の個体配置を全距離で行うと描画と更新コストが過大になる。

## 決定
- Farは面表現、Nearのみ個体配置を行う。
- 草密度 `G`、森密度 `F` で配置確率を制御する。
- インスタンス上限を設定し超過を抑制する。

## 根拠
性能を守りながら近景の没入感を確保できる。

## 影響
密度や上限の変更は性能予算とセットで見直す。

## 代替案
全距離個体配置は予算超過のため不採用。

## 未解決の課題 (Open Issues)
- OI-001: 初期暫定パラメータの確定（視界距離、LOD距離、チャンク生成予算）
  - 背景: 現在はプロトタイプ向けの暫定値で運用している。
  - 影響: 体感品質と性能評価の再現性に差が出る可能性がある。
  - 解消条件: `docs/specs/worldgen-parameters.md` と `docs/specs/performance-targets.md` の値を実測で確定する。
  - 期限/見直し時期: 次回の性能計測サイクル（MVP前）
  - 担当: worker + perf_monitor
  - 状態: Open
  - 関連: docs/specs/worldgen-parameters.md, docs/specs/performance-targets.md
