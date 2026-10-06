# gpui-component 学習リソース (gpui-component = "0.5.1" 時点)

出典: crates.io公開版 `gpui-component-0.5.1` のソースコード(`src/theme/mod.rs`, `src/theme/theme_color.rs`,
`src/title_bar.rs`, `src/icon.rs`, `src/lib.rs`)。

`gpui`本体の知見は `gpui-resume.md` にまとめている。こちらは`gpui-component`ライブラリ固有の知見。

---

## 1. 初期化

`gpui-component`を使うアプリは、起動時に**必ず`gpui_component::init(cx)`を呼ぶ**必要がある(`lib.rs`の
`pub fn init(cx: &mut App)`)。呼ばないとテーマ等のグローバル状態が未登録で、`cx.theme()`などが
panicする可能性が高い。

```rust
Application::new().run(|cx: &mut App| {
    gpui_component::init(cx); // ← ウィンドウを開く前、一番最初に呼ぶ

    cx.open_window(..., |_, cx| cx.new(|_| Root {}))
        .unwrap();
    cx.activate(true);
});
```

`init`内部で実際に呼ばれているもの(`lib.rs` L97〜):

- `theme::init(cx)` … テーマレジストリ登録 + OSのライト/ダーク設定を検知して初期反映
- `global_state::init(cx)`, `root::init(cx)`, `date_picker::init(cx)`, `dock::init(cx)`,
  `input::init(cx)`, `menu::init(cx)`, `table::init(cx)` 等 … 各コンポーネントの初期化

今使っていない機能の初期化も一括で走るが、実害はない。

---

## 2. テーマ・色管理 (`theme`モジュール)

### 2.1 アクセス方法

```rust
use gpui_component::ActiveTheme; // `use gpui_component::*;` していれば不要

cx.theme().danger        // Hsla を返す
cx.theme().title_bar     // タイトルバー専用背景色
```

- `ActiveTheme`トレイトが`App`に`fn theme(&self) -> &Theme`を生やしている
- `Theme`は`ThemeColor`に対して`Deref`実装されているため、**`cx.theme().colors.danger`ではなく
  `cx.theme().danger`と直接書ける**(ここでハマりやすい)
- `Theme::global(cx)` / `Theme::global_mut(cx)` でも同じものを取得できる(`cx.theme()`のほうが簡潔)

### 2.2 ライト/ダーク切り替え

```rust
Theme::change(ThemeMode::Dark, Some(window), cx);   // 明示的に切り替え
Theme::sync_system_appearance(Some(window), cx);    // OS設定に追従させる(initで自動的に1回呼ばれる)
```

- `Theme.mode: ThemeMode`(`Light` / `Dark`)で現在のモードを保持
- `theme.is_dark() -> bool` で判定可能

### 2.3 個別の色を上書きする(ブランドカラー適用など)

`Theme`は`DerefMut`も実装されているので、初期化後に直接書き換えられる:

```rust
Theme::global_mut(cx).primary = rgb(0x2e7d32).into();
```

ただし`Theme::change`(モード切り替え)を呼ぶと`light_theme`/`dark_theme`の設定で丸ごと上書きされるため、
「起動時に一度だけ上書きする」か「`ThemeConfig`側をカスタマイズする」かは設計次第(要追加調査)。

### 2.4 `ThemeColor` 用途別配色表

`Hsla`型のフィールドが約90個ある。全量定義は`theme_color.rs`参照。
以下は用途ごとに整理した実用リファレンス。

---

#### ■ 基本サーフェス・テキスト

| フィールド | 用途 |
|---|---|
| `background` | アプリ全体の基本背景色 |
| `foreground` | 基本テキスト色 |
| `muted` | Skeleton・Switch等の控えめな背景 |
| `muted_foreground` | 非活性テキスト・補助テキスト |
| `overlay` | モーダル等の半透明オーバーレイ |

---

#### ■ ボーダー・フォーカス

| フィールド | 用途 |
|---|---|
| `border` | 汎用ボーダー |
| `ring` | フォーカスリング |
| `input` | Input・Select等のフォームボーダー |
| `drag_border` | ドラッグ操作中のボーダー |
| `window_border` | ウィンドウボーダー（Linuxのみ有効） |

---

#### ■ タイトルバー ★SONATAで使用中

| フィールド | 用途 |
|---|---|
| `title_bar` | タイトルバー背景色 |
| `title_bar_border` | タイトルバー下部ボーダー |
| `secondary_hover` | タイトルバーボタン（最小化・最大化・ハンバーガー・設定）のホバー色。ダーク時は明るく・ライト時は暗くなる |
| `danger` | 閉じるボタンのホバー背景色 |
| `danger_hover` | 閉じるボタンのホバー時により強調したい場合 |

```rust
// 実際の使い方（icon_button.rs）
let hover_color = self.hover_color.unwrap_or(cx.theme().secondary_hover);

// 閉じるボタンだけ danger を渡す（window_controls.rs の render 内）
IconButton::new("close_button", IconName::WindowClose, Some(cx.theme().danger))
```

---

#### ■ ボタン系

各セットは `通常 / _hover / _active / _foreground` の4点構成。

| セット | 用途 |
|---|---|
| `primary*` | 主要アクションボタン（決定・送信等） |
| `secondary*` | 補助ボタン・ゴーストボタン系のホバー |
| `accent` | MenuItem・ListItem等のホバー背景 |
| `accent_foreground` | アクセントテキスト色 |

---

#### ■ ステータス色

各セットは `通常 / _hover / _active / _foreground` の4点構成。

| セット | 用途 |
|---|---|
| `danger*` | 削除・破壊的操作・閉じるボタン |
| `info*` | 情報・通知 |
| `success*` | 成功・完了 |
| `warning*` | 警告・注意 |

---

#### ■ フォーム・入力

| フィールド | 用途 |
|---|---|
| `caret` | テキストカーソル（点滅） |
| `selection` | テキスト選択背景 |
| `link` / `link_hover` / `link_active` | リンクテキスト |

---

#### ■ リスト

| フィールド | 用途 |
|---|---|
| `list` | List・ListItem背景 |
| `list_hover` | ListItemホバー |
| `list_active` | 選択中のListItem |
| `list_active_border` | 選択中ListItemのボーダー |
| `list_even` | 偶数行のストライプ背景 |
| `list_head` | リストヘッダー背景 |

---

#### ■ テーブル

| フィールド | 用途 |
|---|---|
| `table` | テーブル背景 |
| `table_hover` | 行ホバー |
| `table_active` / `table_active_border` | 選択行 |
| `table_even` | 偶数行ストライプ |
| `table_head` / `table_head_foreground` | ヘッダー |
| `table_row_border` | 行間ボーダー |

---

#### ■ タブ

| フィールド | 用途 |
|---|---|
| `tab_bar` | タブバー背景 |
| `tab_bar_segmented` | セグメント型タブバー背景 |
| `tab` / `tab_foreground` | 非アクティブタブ |
| `tab_active` / `tab_active_foreground` | アクティブタブ |

---

#### ■ サイドバー

| フィールド | 用途 |
|---|---|
| `sidebar` | サイドバー背景 |
| `sidebar_border` | サイドバーボーダー |
| `sidebar_foreground` | サイドバーテキスト |
| `sidebar_accent` / `sidebar_accent_foreground` | サイドバーアクセント |
| `sidebar_primary` / `sidebar_primary_foreground` | サイドバー主要要素 |

---

#### ■ スクロールバー・スライダー・その他UI部品

| フィールド | 用途 |
|---|---|
| `scrollbar` | スクロールバー背景 |
| `scrollbar_thumb` / `scrollbar_thumb_hover` | スクロールバーつまみ |
| `slider_bar` / `slider_thumb` | スライダー |
| `progress_bar` | プログレスバー |
| `switch` / `switch_thumb` | トグルスイッチ |
| `skeleton` | ローディングプレースホルダー |
| `popover` / `popover_foreground` | ポップオーバー |
| `group_box` / `group_box_foreground` | グループボックス |
| `accordion` / `accordion_hover` | アコーディオン |
| `tiles` | タイル表示背景 |
| `drop_target` | ドロップ受け入れ領域 |

---

#### ■ チャート・グラフ

| フィールド | 用途 |
|---|---|
| `chart_1`〜`chart_5` | 系列色（折れ線・棒グラフ等） |
| `bullish` | ローソク足の陽線（上昇） |
| `bearish` | ローソク足の陰線（下降） |

---

#### ■ ベースカラー（調整用）

各色に `_light` バリアントあり（より淡い版）。

`red`, `green`, `blue`, `yellow`, `magenta`, `cyan`（各 `_light` あり）

ステータス色やアクセントの代替・調整に使う。ブランドカラー設定時の参照起点にもなる。

---

**SONATA固有メモ**: VectorPlaneのグリッド線・ガイド線等、上記にない色が必要になった場合は独自定数を持つか `ThemeColor` をラップして拡張する（要検討、今後の課題）。

---

## 3. アイコン (`icon`モジュール)

- `IconName` enumで大量のアイコン種類を定義(`WindowClose`, `WindowMinimize`, `WindowMaximize`,
  `WindowRestore` など、タイトルバー向けのものも既にある)
- 各`IconName`は`"icons/close.svg"`のような**相対パス文字列**を返すだけ(`icon.rs`の`fn path()`)
- **注意**: このSVGファイルの実体は`crates.io`公開パッケージには同梱されていない(ローカルの
  `gpui-component-0.5.1`ディレクトリ内を探しても見つからなかった)。使うには:
  1. GPUIの`AssetSource`トレイトを自前実装
  2. アイコンSVG一式を(おそらく`gpui-component`のGitHubリポジトリから)自分のプロジェクトに配置
  3. `Application::new().with_assets(MyAssets)`で起動時に登録
  という追加のアセット管理が必要。SONATAでは一旦保留し、テキスト文字(`"×"`等)で代用する方針にした
  (2026-07-23時点)。

---

## 4. タイトルバー実装 (`title_bar`モジュール)

`src/title_bar.rs`に`TitleBar`という完成品コンポーネントが同梱されている。SONATAでは丸ごと使わず
自作する方針だが、参考にした設計ポイント:

- `TitleBar::title_bar_options() -> TitlebarOptions` … `appears_transparent: true`などを返すヘルパー
- ボタン種別を`ControlIcon` enumにまとめ、`window_control_area()` / `hover_bg()` / `hover_fg()` を
  `match`で一元管理(→ `gpui-resume.md` §4.4の`Render`/`RenderOnce`使い分けメモと合わせて参照)
- `cx.theme().title_bar_border`, `cx.theme().danger` 等、色は全てテーマ経由で取得(ハードコードなし)

---

## 参考ソース(ローカルに展開済み)

```
C:\Users\山田雨馨\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\gpui-component-0.5.1\
├── src\lib.rs                  … init()関数、モジュール一覧
├── src\theme\mod.rs             … Theme構造体, ActiveTheme trait, init/change/sync_system_appearance
├── src\theme\theme_color.rs     … ThemeColor全フィールド定義
├── src\icon.rs                  … IconName enum, SVGパス定義(アセット未同梱に注意)
└── src\title_bar.rs              … 完成品TitleBarコンポーネント(参考実装)
```
