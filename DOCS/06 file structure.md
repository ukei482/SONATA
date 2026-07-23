# 06. File Structure — プロジェクトファイル構成

## 基本方針

- プロジェクトファイル(マニフェスト)は各VectorPlaneのスクリプトを **外部ファイルとして参照する**。
  実体をマニフェスト内に埋め込まない。
- これはXcodeプロジェクトや `Cargo.toml` + ソースファイル群のような構成に近い。
  マニフェストは「実体」ではなく「参照」を持つ。
- 最終的な出力形式(PNG/SVG等)とプロジェクトの編集用ファイル群は明確に分離する
  (ソフトウェア開発における `src/` と `dist/` の関係と同じ)。

## ディレクトリ構成(イメージ)

```
MyProject/
 ├─ project.toml (or .json)        ← マニフェスト:キャンバス設定・階層構造・各VectorPlaneのファイル参照
 ├─ canvas.meta                     ← サイズ・解像度など(作成時に確定・不変) ※別ファイル化は未確定
 ├─ planes/
 │   ├─ plane_a.script              ← VectorPlane Aのスクリプト実体
 │   ├─ plane_a1.script             ← VectorPlane A-1(Aの子)
 │   └─ plane_b.script
 ├─ .cache/
 │   ├─ plane_a.cwasm                ← コンパイル済みキャッシュ(ソースハッシュ紐付け)
 │   └─ plane_a1.cwasm
 └─ exports/
     └─ output.png / output.svg など ← 最終出力(別形式)
```

## マニフェスト(project.toml)のイメージ

```toml
[canvas]
width = 1920
height = 1080
dpi = 300

[[plane]]
id = "plane_a"
parent = "root"
script = "planes/plane_a.script"
transform = { translate = [0, 0], scale = [1.0, 1.0], rotate = 0 }

[[plane]]
id = "plane_a1"
parent = "plane_a"
script = "planes/plane_a1.script"
transform = { translate = [100, 50], scale = [0.5, 0.5], rotate = 15 }
```

- 階層構造・変換情報はマニフェストが真実の情報源(source of truth)。
- スクリプトの中身(`mod`宣言等)とマニフェストの親子関係は必ず一致させるルールを課す。

## Canvas設定の不変性について(未確定)

- サイズ・解像度は作成時のみ確定させたいという要件がある。
- 実現方法の候補:
  1. `canvas.meta` を別ファイルにして、ファイル単位で「不変であること」を構造的に明示する
  2. `project.toml` 内に含めつつ、アプリケーションロジック側で変更を禁止する
- → `07_open_questions.md` に記載、未決定。
