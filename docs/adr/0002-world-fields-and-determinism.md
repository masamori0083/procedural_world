# ADR 0002: ワールド場と決定論

- ステータス: Accepted
- 日付: 2026-03-02

## 文脈
同じ座標で同じ結果を再生成できなければ、無限ワールド運用が破綻する。

## 決定
- 基本場を `H/W/R/F/G` とする。
- シード派生は `world -> region -> chunk -> sample` で固定する。
- LOD0のみ高周波ノイズを許可する。
- 反復順依存を避ける。

## 根拠
再現性、デバッグ容易性、チャンク境界整合の維持。

## 影響
場の追加時は値域と派生ルールの明記が必須になる。

## 代替案
完全ランダム生成は再現不能のため不採用。

## 未解決の課題 (Open Issues)
- OI-001: 初期暫定パラメータの確定（視界距離、LOD距離、チャンク生成予算）
  - 背景: 現在はプロトタイプ向けの暫定値で運用している。
  - 影響: 体感品質と性能評価の再現性に差が出る可能性がある。
  - 解消条件: `docs/specs/worldgen-parameters.md` と `docs/specs/performance-targets.md` の値を実測で確定する。
  - 期限/見直し時期: 次回の性能計測サイクル（MVP前）
  - 担当: worker + perf_monitor
  - 状態: Open
  - 関連: docs/specs/worldgen-parameters.md, docs/specs/performance-targets.md
