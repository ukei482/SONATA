# GPUI 学習リソース (gpui = "0.2.2" 時点)

出典: crates.io公開版 `gpui-0.2.2` のソースコード(`_ownership_and_data_flow.rs`, `styled.rs`,
`interactive.rs`, `elements/div.rs`)および同梱 `examples/`(`hello_world.rs`, `uniform_list.rs` 等)。

---

## 1. GPUIの仕様・考え方まとめ

### 1.1 全体構造

GPUIアプリの起動は必ずこの形:

```rust
fn main() {
    Application::new().run(|cx: &mut App| {
        // ここでウィンドウを開いたり、初期状態を作ったりする
        cx.open_window(WindowOptions::default(), |_window, cx| {
            cx.new(|_cx| MyRootView { /* ... */ })
        })
        .unwrap();
    });
}
```

- `Application` … アプリ全体のブートストラップ(プラットフォームループの起動)
- `App` (`cx`) … アプリ全体を所有する唯一のコンテキスト。ウィンドウを開く・グローバル状態を持つなど「アプリレベルのサービス」への入口
- `cx.open_window(options, build_root_view)` … OSウィンドウを開き、その中身になるルートエンティティを構築する

### 1.2 所有権モデル (Entity / Context)

GPUIの状態はすべて `App` が一元的に所有する。参照は `Entity<T>`(`Rc`に似た参照カウント付きハンドル)経由で行う。

```rust
struct Counter { count: usize }

// 生成(所有権はAppが持つ、返るのはハンドル)
let counter: Entity<Counter> = cx.new(|_cx| Counter { count: 0 });

// 読み取り
let n = counter.read(cx).count;

// 更新(&mut Counter, &mut Context<Counter> が渡ってくる)
counter.update(cx, |counter, cx| {
    counter.count += 1;
    cx.notify(); // 「状態が変わった」と観測者に通知 → 再描画がトリガーされる
});
```

- `Entity<T>` は型付きハンドル。`.clone()` で参照カウントが増えるだけで中身は増えない
- `Context<T>` は `App` のラッパーで「今どのエンティティを操作しているか」の情報を追加で持つ
- **`cx.notify()` を呼ばないと再レンダリングされない** ← 最初にハマりやすいポイント

### 1.3 観測・イベント (observe / subscribe)

| 仕組み | 用途 | 発行側 | 受信側 |
|---|---|---|---|
| `notify` + `observe` | 「状態が変わった」ことだけを伝える | `cx.notify()` | `cx.observe(&entity, \|self, entity, cx\| {...}).detach()` |
| `emit` + `subscribe` | 型付きイベントを流す | `impl EventEmitter<MyEvent> for T {}` → `cx.emit(MyEvent{..})` | `cx.subscribe(&entity, \|self, entity, event: &MyEvent, cx\| {...}).detach()` |

`.detach()` を呼ばないと `Subscription` がドロップされた時点で購読が切れる点に注意(変数に保持して自分で寿命管理することも可能)。

### 1.4 描画 (`Render` トレイト)

画面に出す各エンティティは `Render` を実装する。`render()` は状態からUI木を**都度作り直す**(仮想DOM的・宣言的)。

```rust
impl Render for HelloWorld {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .size(px(200.0))
            .child("Hello")
    }
}
```

- `Window` … 今描画対象になっているウィンドウ固有の情報(フォーカス、入力状態など)
- `Context<Self>` … このエンティティ用のコンテキスト。ここから `cx.notify()` や `cx.emit()` などを呼ぶ
- ルート要素は基本的に `div()` から組み立て、Tailwind CSS風のメソッドチェーンでスタイルを付ける(§2参照)

### 1.5 イベントハンドリング

`div()` にイベントリスナーをメソッドチェーンで付ける。クリック可能にするなら要素に `.id(...)` を付ける必要がある場合が多い(リスト内など)。

```rust
div()
    .id("my-button")
    .cursor_pointer()
    .on_click(|event: &ClickEvent, window, cx| {
        println!("clicked!");
    })
```

代表的なハンドラ(`elements/div.rs` 実装より): `on_click`, `on_mouse_down`, `on_mouse_up`,
`on_mouse_down_out`, `on_mouse_up_out`, `on_scroll_wheel`, `on_drag`, `on_drag_move`, `on_hover`,
`on_key_down`。いずれも `impl Fn(&Event, &mut Window, &mut App) + 'static` を受け取る。

### 1.6 リスト表示

大量データは `uniform_list("id", count, cx.processor(|this, range, window, cx| { ... }))` で仮想化して描画する(画面内の行だけを都度生成)。`examples/uniform_list.rs` 参照。

### 1.7 フォーカス・キーボード入力

- `FocusHandle` をエンティティに保持し、要素に `.track_focus(&focus_handle)` で紐付ける
- `.focusable()` でフォーカス可能要素にする
- `on_key_down` でキー入力を拾う(実務ではアクション/キーマップ経由が多い。`keymap.rs`, `action.rs` 参照)

---

## 2. スタイリング・メソッド チートシート

GPUIの `Styled` トレイトはTailwind CSSのユーティリティクラス命名をほぼそのまま踏襲している。
`div()` を含め `Styled` を実装する要素なら以下が使える。

### レイアウト(Flex/Grid)

| メソッド | 効果 |
|---|---|
| `.flex()` | `display: flex` |
| `.flex_col()` / `.flex_row()` | 縦方向 / 横方向 |
| `.flex_col_reverse()` / `.flex_row_reverse()` | 逆順 |
| `.flex_1()` / `.flex_auto()` / `.flex_none()` | flex-grow/shrink指定 |
| `.flex_wrap()` / `.flex_nowrap()` | 折り返し |
| `.items_start()` / `.items_center()` / `.items_end()` / `.items_baseline()` | align-items |
| `.justify_start()` / `.justify_center()` / `.justify_end()` / `.justify_between()` / `.justify_around()` | justify-content |
| `.grid()` / `.grid_cols(n)` / `.grid_rows(n)` | グリッドレイアウト |
| `.col_span(n)` / `.row_span(n)` | セル結合 |
| `.gap_N()` (`gap_1`〜) | 子要素間の余白 |

### サイズ

| メソッド | 効果 |
|---|---|
| `.size(px(N))` / `.size_full()` / `.size_N()` | 幅高さ同時指定 |
| `.w(...)` / `.w_full()` / `.w_N()` | 幅 |
| `.h(...)` / `.h_full()` / `.h_N()` | 高さ |
| `px(f32)` / `rems(f32)` / `relative(f32)` | 長さの単位ヘルパー関数 |

### 余白 (`padding_style_methods!` / `margin_style_methods!` が生成)

| メソッド | 効果 |
|---|---|
| `.p_N()` / `.px_N()` / `.py_N()` / `.pt_N()` / `.pb_N()` / `.pl_N()` / `.pr_N()` | padding |
| `.m_N()` / `.mx_N()` / `.my_N()` / `.mt_N()` / `.mb_N()` / `.ml_N()` / `.mr_N()` | margin |
| `.gap_N()` / `.gap_x_N()` / `.gap_y_N()` | flex/gridの子要素間の余白 |

`N` はTailwind CSSと同じ**非連続な数値スケール**(`gpui-macros-0.2.2/src/styles.rs` の
`box_style_suffixes()` に定義)。存在しない数値を使うとメソッド自体が存在せずコンパイルエラーになる
(例: `py_50()` は存在しない → `py_48()` か `py_56()` を使う)。

| `N` | 実寸 | `N` | 実寸 | `N` | 実寸 |
|---|---|---|---|---|---|
| `0` | 0px | `6` | 24px | `24` | 96px |
| `0p5` | 2px (0.125rem) | `7` | 28px | `32` | 128px |
| `1` | 4px | `8` | 32px | `40` | 160px |
| `1p5` | 6px | `9` | 36px | `48` | 192px |
| `2` | 8px | `10` | 40px | `56` | 224px |
| `2p5` | 10px | `11` | 44px | `64` | 256px |
| `3` | 12px | `12` | 48px | `72` | 288px |
| `3p5` | 14px | `16` | 64px | `80` | 320px |
| `4` | 16px | `20` | 80px | `96` | 384px |
| `5` | 20px | | | `112` | 448px |
| | | | | `128` | 512px |

- `12`までは1刻み(`0p5`〜`3p5`だけ0.5刻みで、小数点を`p`に置き換えて表記)
- `12`を超えると`16, 20, 24, 32...`と急に4刻み以上になる(Tailwind本家と同じ設計)
- 上記の刻みに無い任意の値がどうしても必要な場合は、`.p_0()`等ではなく `PaddingRefinement` を
  直接いじる `.style()` 経由 or `px(f32)` を受ける低レベルAPIを使う(要調査、ロードマップの発展課題)

### 色・背景・ボーダー

| メソッド | 効果 |
|---|---|
| `.bg(rgb(0x2e7d32))` / `.bg(gpui::red())` | 背景色(`Hsla`/`Rgba`に変換可能な値を受ける) |
| `.text_color(rgb(...))` | 文字色 |
| `.border_1()`〜`.border_N()` | ボーダー太さ(`border_style_methods!`生成) |
| `.border_color(rgb(...))` | ボーダー色 |
| `.border_dashed()` | 破線 |
| `.rounded_*()` (`rounded_sm/md/lg/full` 等) | 角丸 |
| `.shadow_sm/md/lg()` (`box_shadow_style_methods!`生成) | ドロップシャドウ |
| `.opacity(f32)` | 不透明度 |

### テキスト

| メソッド | 効果 |
|---|---|
| `.text_xs/sm/base/lg/xl/2xl/3xl()` | フォントサイズ |
| `.text_size(px_or_rems)` | 任意サイズ |
| `.font_weight(FontWeight::BOLD)` | 太さ |
| `.italic()` / `.not_italic()` | 斜体 |
| `.underline()` / `.line_through()` | 装飾 |
| `.text_left/center/right()` | 揃え |
| `.truncate()` / `.text_ellipsis()` / `.line_clamp(n)` | 省略表示 |
| `.whitespace_normal()` / `.whitespace_nowrap()` | 折り返し制御 |

### 位置・表示制御(`position_style_methods!` / `overflow_style_methods!` / `visibility_style_methods!` / `cursor_style_methods!` 生成)

| メソッド | 効果 |
|---|---|
| `.absolute()` / `.relative()` | position |
| `.inset_0()` / `.top_N()` / `.left_N()` 等 | 座標 |
| `.overflow_hidden()` / `.overflow_scroll()` | overflow |
| `.hidden()` / `.block()` | display |
| `.cursor_pointer()` / `.cursor_default()` 等 | マウスカーソル形状 |
| `.z_index` 系 | 重なり順(内部はスタイル直接指定のことも) |

### イベント(`elements/div.rs`)

| メソッド | 用途 |
|---|---|
| `.id("unique-id")` | インタラクティブ要素に必須(特にリスト内) |
| `.on_click(\|event, window, cx\| {...})` | クリック |
| `.on_mouse_down/up(button, \|event, window, cx\| {...})` | マウスボタン |
| `.on_mouse_down_out/up_out(...)` | 要素外クリック(ポップアップ閉じる等に便利) |
| `.on_hover(\|is_hovered: &bool, window, cx\| {...})` | ホバー |
| `.on_scroll_wheel(...)` | スクロール |
| `.on_drag(...)` / `.on_drag_move(...)` | ドラッグ |
| `.on_key_down(...)` | キー入力 |
| `.track_focus(&focus_handle)` / `.focusable()` | フォーカス管理 |

### エンティティ・コンテキスト操作(`App` / `Context<T>`)

| メソッド | 用途 |
|---|---|
| `cx.new(\|cx\| T {...})` | エンティティ生成 → `Entity<T>` |
| `entity.read(cx)` | 現在の状態を不変参照で取得 |
| `entity.update(cx, \|state, cx\| {...})` | 状態を可変更新 |
| `cx.notify()` | 「変更した」と通知(再描画トリガー) |
| `cx.observe(&entity, \|self, entity, cx\| {...}).detach()` | 他エンティティの変更を購読 |
| `cx.emit(MyEvent {..})` / `impl EventEmitter<MyEvent> for T {}` | イベント発行 |
| `cx.subscribe(&entity, \|self, entity, event, cx\| {...}).detach()` | イベント購読 |
| `cx.open_window(options, build_root)` | ウィンドウを開く |
| `cx.activate(true)` | アプリをフォアグラウンドに |
| `cx.processor(\|this, arg, window, cx\| {...})` | `uniform_list` 等のコールバック生成 |

---

## 3. GPUI習得ロードマップ(ステップバイステップ)

### ステップ0: 前提

- [x] `Cargo.toml` に `gpui = "0.2"` 追加済み(本プロジェクトで完了)
- [x] `cargo build` / `cargo run` で最小ウィンドウが表示できることを確認済み

### ステップ1: 所有権モデルを体に入れる(1〜2日)

目標: `Entity` / `Context` / `notify` / `observe` / `subscribe` の違いを迷わず言えるようにする。

- [ ] `_ownership_and_data_flow.rs` のCounter例を実際に自分でタイプして動かす
- [ ] Counterを2つ作り、`observe` で連動させる版と `subscribe`+`EventEmitter` で連動させる版の両方を書いてみる
- [ ] `cx.notify()` を意図的に消して「画面が更新されない」バグを体験する(効果を体感するのが目的)

### ステップ2: 静的UIとスタイリング(2〜3日)

目標: `div()` + Tailwind風メソッドで画面レイアウトを組めるようになる。

- [ ] `hello_world.rs` を写経(既にsrc/main.rsで実施済み)
- [ ] `flex_col` / `flex_row` / `gap_*` / `p_*` / `rounded_*` / `border_*` を組み合わせてカード状UIを1枚作る
- [ ] `examples/text.rs`, `examples/gradient.rs`, `examples/shadow.rs` を眺めて表現の幅を掴む

### ステップ3: 状態を持つ動くUI(3〜5日)

目標: クリックで状態が変わり、画面に反映されるアプリを作る。

- [ ] 「+1ボタン」付きカウンターアプリを自作(`on_click` → `entity.update` → `cx.notify()`)
- [ ] `examples/uniform_list.rs` を参考に、Vec<String>を仮想リスト表示するアプリを作る
- [ ] `on_hover` でスタイルを変える(ホバー時に背景色が変わるボタン)

### ステップ4: 入力・フォーカス・キーボード(3〜5日)

- [ ] `examples/input.rs` を写経し、テキスト入力欄を作る
- [ ] `examples/tab_stop.rs` を読み、Tabキーでのフォーカス移動の仕組みを理解する
- [ ] `on_key_down` でショートカットキー(例: Escで閉じる)を実装する

### ステップ5: 複数ウィンドウ・ウィンドウ管理(2〜3日)

- [ ] `examples/window.rs`, `examples/window_positioning.rs` を読む
- [ ] `WindowOptions` の各種設定(サイズ、タイトルバー、リサイズ可否)を変えて挙動を確認
- [ ] `examples/on_window_close_quit.rs` でアプリ終了処理を理解

### ステップ6: 画像・SVG・アニメーション(任意、2〜3日)

- [ ] `examples/image_loading.rs`, `examples/svg/svg.rs` を試す
- [ ] `examples/animation.rs` でアニメーションAPIに触れる

### ステップ7: gpui-component導入(1週間目安)

目標: 素の `div()` 積み上げから卒業し、実用的なコンポーネント資産を使う。

- [ ] `Cargo.toml` に `gpui-component = "0.5"` を追加(依存する `gpui` は `^0.2.2` で互換確認済み)
- [ ] ボタン・入力欄・リストなど既存コンポーネントに置き換えて、自作コードとの書き味の違いを比較
- [ ] gpui-componentのテーマ機構(ダーク/ライト切り替えなど)を試す

### ステップ8: 自分のアプリ設計(継続)

- [ ] 作りたいアプリの画面構成をリストアップ
- [ ] 状態(Entity)の分割方針を決める(1画面1エンティティか、機能ごとに分けるか)
- [ ] イベント設計(どのユーザー操作がどの状態変更を引き起こすか)を先に書き出してから実装に入る

---

## 4. カスタムタイトルバー実装ノート(gpui = 0.2.2, gpui-component = 0.5.1)

自作タイトルバー(SONATAで着手)を調べる過程で判明した、公式ドキュメントに載っていない実装知見。

### 4.1 システム標準の枠を消す

`WindowOptions.titlebar: Option<TitlebarOptions>` に以下を渡すと、OS標準のタイトルバー描画が無効になる(`platform.rs` L1246〜)。

```rust
titlebar: Some(TitlebarOptions {
    title: Some("MyApp".into()),
    appears_transparent: true, // ← これがキモ。macOS/Windows専用
    traffic_light_position: None, // macOSの信号機ボタン位置。Windows/Linuxでは無視される
}),
```

Linux(Wayland)向けには別枠で `WindowOptions.window_decorations: Option<WindowDecorations>` がある(クライアント/サーバー側装飾の切り替え)。

### 4.2 OSネイティブな当たり判定 `WindowControlArea`

`window.rs` の `WindowControlArea` enum(L479〜)と、`Styled` 拡張の `.window_control_area(area)` メソッドで、`div()`に「ここはドラッグ領域/最小化/最大化/閉じるボタンだ」とOSに直接申告できる。

```rust
div().window_control_area(WindowControlArea::Drag) // ドラッグでOS標準のウィンドウ移動になる
```

- 種類: `WindowControlArea::{Drag, Close, Max, Min}`
- **Windows/macOSでは、このスタイルを付けたボタンはクリックイベントを自前で拾わなくてもOS側が検知して処理してくれる**(内部的に `window.insert_window_control_hitbox()` 経由でOSのヒットテスト、Windowsで言う`WM_NCHITTEST`相当に登録される)。
- **Linuxだけは例外**で、`on_mouse_down`/`on_click`を自前で書いて`window.minimize_window()`等を明示的に呼ぶ必要がある(`gpui-component`の`title_bar.rs`で`cfg!(target_os = "linux")`分岐が実在)。

### 4.3 ウィンドウ操作・状態取得API(`Window`, `window.rs`)

| メソッド | 用途 |
|---|---|
| `window.is_maximized() -> bool` | 最大化中か(ボタンのアイコン切り替えに使う) |
| `window.minimize_window()` | 最小化 |
| `window.zoom_window()` | 最大化⇄元に戻すのトグル |
| `window.toggle_fullscreen()` | 全画面表示の切り替え |
| `window.is_fullscreen() -> bool` | 全画面中か |
| `window.remove_window()` | ウィンドウを閉じる |
| `window.start_window_move()` | 手動でウィンドウ移動を開始(Linux/Waylandのフォールバック用途で使用例あり) |
| `window.titlebar_double_click()` | タイトルバーダブルクリック時のOS標準動作(macOSのズーム等)を発火 |

### 4.4 `Render` vs `RenderOnce` の使い分け(ハマったポイント)

状態を持たない部品(ボタン列など)を`Render`(`Entity`前提)で作ってしまうと、`cx.new(...)`で明示的に生成してハンドル(`Entity<T>`)を経由しないと使えず、親の`render()`内でその場で直接組み立てられない。

- **`Render`**: `fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement`。`cx.new(|_| T {...})` で `Entity<T>` を発行してもらい、そのハンドルを保持して `.child(entity)` で埋め込む。内部状態(ホバー中フラグ等)を持たせたい部品向け。
- **`RenderOnce`**(`#[derive(IntoElement)]`を構造体に付与): `fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement`(`self`は値渡し、第2引数は`Context<Self>`ではなく`App`)。`cx.new`を経由せず`TitleBar {}`のようにただの構造体リテラルとして`.child()`に直接渡せる。状態を持たない使い捨ての部品向け。

**判断基準**: 今その部品が内部状態(独自の`Context`)を必要としているか?していないなら`RenderOnce`の方が圧倒的にシンプル。必要になった時点で`Render`に昇格すればよい。

### 4.5 幅・高さを刻み値以外で指定したい場合

§2の`h_N`/`w_N`はTailwind風の非連続スケールだが、`gpui-macros-0.2.2/src/styles.rs`の`generate_custom_value_setter`により、刻みとは別に**任意の値を渡せる素の`.h(...)`/`.w(...)`**が生成されている(ソース上に`fn h(...)`という記述はなく、マクロ展開でしか存在しないため`grep`では見つからない)。

```rust
.h(px(34.0))   // 好きなピクセル値
.h(rems(2.5))  // remでも可(Intoで変換できる型なら何でも)
```

### 4.7 カスタムコンポーネントにクリックコールバックを持たせる

`RenderOnce` を実装するカスタムコンポーネントに `on_click` コールバックをフィールドとして持たせるパターン。

**`div().on_click()` の実際のシグネチャ**（`elements/div.rs:1117` より確認済み）:

```rust
fn on_click(mut self, listener: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self
```

**フィールドの型**:

`impl Fn(...)` は構造体フィールドに直接は持てない（サイズ不定）。`Box<dyn Fn(...)>` で包む必要がある。

```rust
pub struct MyButton {
    on_click: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}
```

**ビルダーメソッドの形**:

受け取る側は `impl Fn(...) + 'static`、格納時に `Box::new()` で包む。

```rust
pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
    self.on_click = Some(Box::new(handler));
    self
}
```

**`render()` 内での適用**:

`let mut base = div()...` として `mut` で宣言し、`if let` で条件付きにチェーンする。

```rust
fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
    let mut base = div().id(self.id)/* ...スタイル... */;

    if let Some(area) = self.window_control_area {
        base = base.window_control_area(area);
    }
    if let Some(handler) = self.on_click {
        base = base.on_click(handler);
    }
    base
}
```

### 4.6 参考実装

`gpui-component-0.5.1/src/title_bar.rs` に、上記すべてを組み合わせた実装例がある(最小化/最大化/閉じるボタン、ドラッグ領域、Linux分岐、ダブルクリックでの最大化など一式)。ゼロから設計に迷ったら一度通して読む価値がある。

---

## 参考ソース(ローカルに展開済み)

```
C:\Users\山田雨馨\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\gpui-0.2.2\
├── src\_ownership_and_data_flow.rs   … 所有権モデルの公式解説(★最初に読む)
├── src\styled.rs                    … スタイリングAPI定義
├── src\window.rs                    … WindowControlArea, is_maximized等ウィンドウ操作API
├── src\platform.rs                  … WindowOptions, TitlebarOptions定義
├── src\interactive.rs / elements\div.rs … イベントAPI定義
└── examples\                        … 動く実例集(hello_world, input, uniform_list, animation 等)

C:\Users\山田雨馨\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\gpui-macros-0.2.2\
└── src\styles.rs                    … h_N/w_N等スタイルメソッドのマクロ生成元

C:\Users\山田雨馨\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\gpui-component-0.5.1\
└── src\title_bar.rs                 … カスタムタイトルバーの実装実例(★4章の元ネタ)
```

GitHub本家(Zedエディタ本体): https://github.com/zed-industries/zed
公式サイト: https://gpui.rs
