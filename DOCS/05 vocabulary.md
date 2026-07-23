# 05. Vocabulary — 描画API語彙

## 設計方針: コアはプリミティブのみ、グラフ用語彙は上位ライブラリ

SONATAはグラフ描画専用ツールではなく、グラフィックデザイン全般にも使える汎用ツールを目指す。
そのため、コアAPI(LayerContext)は **プリミティブな図形描画のみ** を提供し、
`axis` / `plot` / `scatter` のようなグラフ特有の語彙は、
プリミティブを組み合わせた **「標準ライブラリ」として別レイヤーに切り出す**。

これはGPUIが「div一つで何でも作れる」ミニマルなコアを持ち、
その上に便利なコンポーネントを積み上げる思想と同じ考え方。

## 1. 基本図形(Shape) — コアAPI

```rust
ctx.line(from: Point, to: Point)
ctx.path()                          // 複数点をつなぐ自由曲線
ctx.circle(center: Point, radius: f32)
ctx.rect(origin: Point, size: Size)
ctx.polygon(points: &[Point])
ctx.bezier(p0, p1, p2, p3)          // 3次ベジェ
ctx.arc(center, radius, start_angle, end_angle)
```

## 2. パスビルダー — コアAPI

```rust
ctx.path()
    .move_to(0.0, 0.0)
    .line_to(1.0, 1.0)
    .curve_to(cp1, cp2, end)
    .close()
```

## 3. スタイル(モディファイア方式) — コアAPI

SwiftUIの `.foregroundColor()` 的なモディファイアチェーンを踏襲する。

```rust
.stroke(Color)
.fill(Color)
.width(f32)              // 線幅
.opacity(f32)
.dash(pattern: &[f32])   // 破線
.cap(LineCap::Round)     // 端点の形状
.join(LineJoin::Miter)   // 接合部の形状
```

## 4. 座標変換API — コアAPI

```rust
ctx.translate(dx, dy)
ctx.scale(sx, sy)
ctx.rotate(radians)
ctx.with_transform(matrix, |ctx| { ... })  // スコープ限定の変換

// 非アフィン変換(自動分類対象、03_transforms.md参照)
ctx.log_scale_y(base: f32)
ctx.custom_warp(forward: fn(Point) -> Point, inverse: fn(Point) -> Point)
```

## 5. グラフ特有の語彙(標準ライブラリ、コアではない)

```rust
ctx.axis(Axis::X)                   // X軸を描く
ctx.axis(Axis::Y)
ctx.grid(spacing: f32)              // グリッド線
ctx.plot(points: &[(f32, f32)])     // 折れ線グラフ
ctx.scatter(points: &[(f32, f32)])  // 散布図
ctx.function(f: impl Fn(f32) -> f32, range: Range<f32>) // 数式から自動サンプリング
ctx.bar(x: f32, height: f32, width: f32)
ctx.label(text: &str, at: Point)    // テキスト注釈
```

## 6. アニメーション連動の語彙

```rust
ctx.lerp(a, b, t)               // 線形補間
ctx.ease_in_out(t)              // イージング関数
ctx.time()                       // 現在のt取得
```

## 未確定事項

- コアAPIと標準ライブラリの境界線の厳密な定義(どこまでコアに入れるか)
- `LayerContext`の実際のRustトレイト/構造体としての設計(まだ未着手)
- WASM境界を越える呼び出しコストを考慮した、メソッドチェーンの内部表現
  (「見た目はビルダーパターン、内部的にはフレーム単位でコマンド列をまとめて渡す」方式を想定)
