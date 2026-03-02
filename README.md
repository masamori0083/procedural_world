# Bevy Procedural World Prototype

Bevyベースで、無限に近いプロシージャルワールドを探索するためのプロトタイププロジェクトです。  
対象はPCのみ、移動は徒歩/走行、世界はシードから決定論的に再現します。

## 目的
- NxNチャンク + 3段LOD（Near/Mid/Far）で安定したストリーミングを実現する
- 森・山・川・平原のバイオームを連続場で生成する
- Rust構造の学習を兼ねて、設計理由を文書として残す

## 現在の設計方針
- 生成場: `H`(高さ), `W`(湿り気), `R`(川強度), `F`(森密度), `G`(草密度)
- ECS段階分離: `Field -> Mesh -> Spawn -> Despawn`
- 河川: Macro（河川網）+ Micro（川床/水面）
- 植生: Farは面、Nearのみ個体配置
- ADR運用: 設計変更時は `docs/adr` を更新

## ディレクトリ構成
- `AGENTS.md`: 開発憲法（CI、決定論、ECS分離、ADR更新規約）
- `.codex/config.toml`: マルチエージェント設定
- `.agents/skills/`: プロジェクト固有スキル定義
- `.agents/agents/`: エージェントの役割定義
- `docs/adr/`: アーキテクチャ意思決定記録
- `docs/reviews/`: architecture_reviewerの学習ログ
- `docs/specs/`: MVP要件、生成パラメータ、性能目標
  - `docs/specs/parameter-map.md`: パラメータの場所と影響の対応表
  - `docs/specs/next-goals.md`: 次の実装目標と優先順
- `docs/handover/`: 次エージェント向け引き継ぎノート

## エージェント運用
- `explorer`: 調査専用（read-only）
- `worker`: 実装専用（write）
- `architecture_reviewer`: 非ブロッキングで設計理由を記録（read-only）
- `perf_monitor`: 性能計測と予算逸脱検知（read-only）
- 専門家: `terrain_architect`, `hydro_engineer`, `vegetation_designer`

## ドキュメント運用ルール
- 新規ADRは `docs/adr/TEMPLATE.md` を複製して作成する
- ADRには必ず `未解決の課題 (Open Issues)` を含める
- 実装意図の詳細は `docs/reviews/` に行番号付きで残す

## 次の実装候補（MVP）
1. 地形場 `H/W` とチャンクメッシュ生成
2. 3段LOD切替（ヒステリシス付き）
3. Near範囲の植生スポーン（Farは面表現）
4. 河川 `R` のMacro/Micro導入
