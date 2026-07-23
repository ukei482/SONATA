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

### 2.4 `ThemeColor` 一覧(カテゴリ別)

`Hsla`型(色相・彩度・輝度・不透明度)のフィールドが約90個ある。全量は`theme_color.rs`参照。
用途別に分類すると:

| カテゴリ | 主なフィールド |
|---|---|
| 基本 | `background`, `foreground`, `border`, `muted`, `muted_foreground`, `ring`, `selection`, `overlay`, `transparent` |
| ステータス色(各々 通常/`_hover`/`_active`/`_foreground`の4点セットが多い) | `danger*`, `info*`, `success*`, `warning*` |
| ベースカラー(単色 + `_light`版) | `red`, `green`, `blue`, `yellow`, `magenta`, `cyan`(各 `_light`あり) |
| ボタン系 | `primary*`, `secondary*` |
| 入力・フォーム | `input`, `caret`, `link`, `link_hover`, `link_active` |
| リスト | `list`, `list_active`, `list_active_border`, `list_even`, `list_head`, `list_hover` |
| テーブル | `table`, `table_active`, `table_active_border`, `table_even`, `table_head`, `table_head_foreground`, `table_hover`, `table_row_border` |
| タブ | `tab`, `tab_active`, `tab_active_foreground`, `tab_bar`, `tab_bar_segmented`, `tab_foreground` |
| サイドバー | `sidebar`, `sidebar_accent`, `sidebar_accent_foreground`, `sidebar_border`, `sidebar_foreground`, `sidebar_primary`, `sidebar_primary_foreground` |
| **タイトルバー** | `title_bar`, `title_bar_border` ← 今回の自作タイトルバーにそのまま使える |
| スクロールバー | `scrollbar`, `scrollbar_thumb`, `scrollbar_thumb_hover` |
| その他部品 | `popover`, `popover_foreground`, `skeleton`, `switch`, `switch_thumb`, `slider_bar`, `slider_thumb`, `progress_bar`, `group_box`, `group_box_foreground`, `tiles`, `drag_border`, `drop_target`, `window_border` |
| チャート用 | `chart_1`〜`chart_5`, `bullish`(陽線), `bearish`(陰線) |

**使い分けの指針**: 汎用的な「危険操作(閉じるボタン等)」は`danger*`、既存コンポーネントに寄せたいUIは
用途に対応するフィールド(タイトルバーなら`title_bar*`)、SONATA独自の要素(VectorPlaneのグリッド線等)は
このセットに無い色が要るはずなので、その時は独自に定数を持つか`ThemeColor`を拡張するかの判断が必要
(要検討、ロードマップの発展課題)。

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
