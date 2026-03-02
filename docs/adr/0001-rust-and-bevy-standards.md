# ADR 0001: Rust/Bevy実装標準

- ステータス: Accepted
- 日付: 2026-03-02

## 文脈
無限ワールド生成では変更頻度が高く、Rust構造の崩れが不具合と性能劣化を招きやすい。

## 決定
- 本番経路で `unwrap` / `expect` を禁止する。
- `unsafe` は原則禁止し、例外時はADR記録を必須化する。
- 可視性は `pub(crate)` 優先とする。
- ECS責務を段階分離する。

## 根拠
保守性、学習効率、障害解析性の確保。

## 影響
実装速度より一貫性を優先する。初期コストは増えるが長期の破綻を減らす。

## 代替案
個人裁量に任せる案は再現性が低く不採用。

## 未解決の課題 (Open Issues)
- OI-001: 初期暫定パラメータの確定（視界距離、LOD距離、チャンク生成予算）
  - 背景: 現在はプロトタイプ向けの暫定値で運用している。
  - 影響: 体感品質と性能評価の再現性に差が出る可能性がある。
  - 解消条件: `docs/specs/worldgen-parameters.md` と `docs/specs/performance-targets.md` の値を実測で確定する。
  - 期限/見直し時期: 次回の性能計測サイクル（MVP前）
  - 担当: worker + perf_monitor
  - 状態: Open
  - 関連: docs/specs/worldgen-parameters.md, docs/specs/performance-targets.md
