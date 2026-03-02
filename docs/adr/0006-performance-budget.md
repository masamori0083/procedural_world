# ADR 0006: 性能予算管理

- ステータス: Accepted
- 日付: 2026-03-02

## 文脈
無限生成では機能追加ごとに負荷が増え、体感品質が崩れやすい。

## 決定
- 目標を60FPS（16.6ms/frame）とする。
- 計測条件を固定し、比較可能な記録を残す。
- チャンク生成、描画、植生更新の予算を分離管理する。

## 根拠
性能劣化の早期検知と、改善優先順位の明確化。

## 影響
新機能追加時は計測結果の提示を必須化する。

## 代替案
体感のみで判断する運用は不採用。

## 未解決の課題 (Open Issues)
- OI-001: 初期暫定パラメータの確定（視界距離、LOD距離、チャンク生成予算）
  - 背景: 現在はプロトタイプ向けの暫定値で運用している。
  - 影響: 体感品質と性能評価の再現性に差が出る可能性がある。
  - 解消条件: `docs/specs/worldgen-parameters.md` と `docs/specs/performance-targets.md` の値を実測で確定する。
  - 期限/見直し時期: 次回の性能計測サイクル（MVP前）
  - 担当: worker + perf_monitor
  - 状態: Open
  - 関連: docs/specs/worldgen-parameters.md, docs/specs/performance-targets.md
