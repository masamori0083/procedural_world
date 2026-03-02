# ADR 0004: 河川のMacro/Micro二段設計

- ステータス: Accepted
- 日付: 2026-03-02

## 文脈
リアルタイムで完全流体シミュレーションを行うと計算負荷が高い。

## 決定
- Macroで河川網 `R(x,z)` を生成する。
- Microで川床カービング、水面、岸遷移をNear中心に作る。
- 地形整合を水面表現より優先する。

## 根拠
軽量化しつつ、遠景から近景まで川の連続性を保ちやすい。

## 影響
河川仕様変更時は `R` とカービング規約の同時更新が必要。

## 代替案
全面流体シミュレーションは試作段階で不採用。

## 未解決の課題 (Open Issues)
- OI-001: 初期暫定パラメータの確定（視界距離、LOD距離、チャンク生成予算）
  - 背景: 現在はプロトタイプ向けの暫定値で運用している。
  - 影響: 体感品質と性能評価の再現性に差が出る可能性がある。
  - 解消条件: `docs/specs/worldgen-parameters.md` と `docs/specs/performance-targets.md` の値を実測で確定する。
  - 期限/見直し時期: 次回の性能計測サイクル（MVP前）
  - 担当: worker + perf_monitor
  - 状態: Open
  - 関連: docs/specs/worldgen-parameters.md, docs/specs/performance-targets.md
