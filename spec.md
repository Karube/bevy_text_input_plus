# bevy\_text\_input\_plus 要件定義 (v0.1.0 – macOS / Text2d)

## 1. 目的

Bevy 0.16 向けに **IME 対応かつ複数行編集可能** なテキスト入力フィールドを提供するプラグイン **bevy\_text\_input\_plus** を開発し、日本語などのマルチバイト文字入力を macOS 上で快適に行えるようにする。将来的には全プラットフォームをサポートする前提で設計する。

## 2. スコープ

| 項目         | 内容                                                   |
| ---------- | ---------------------------------------------------- |
| 対象プラットフォーム | **macOS (x86\_64 & Apple Silicon)**                  |
| Bevy バージョン | **0.16.x** 固定（API 変更時は追随）                            |
| 描画エンジン     | **Text2d** を使用して文字列・キャレット・Preedit を描画                |
| 依存ライブラリ    | winit 0.30 (Bevy 同梱)、cosmic‑text または fontdue（フォント計測） |
| 非対象 (現時点)  | Windows / Linux / Web / iOS / Android（後続バージョンで対応予定）  |

## 3. 機能要件 (F)

| ID | 要件                  | 詳細 / 受入れ基準                                                                       |
| -- | ------------------- | -------------------------------------------------------------------------------- |
| F1 | IME による文字入力         | **IME 有効時**に `Ime::Preedit` / `Ime::Commit` イベントを処理し、変換中テキストと確定テキストをフィールドへ反映できる。 |
| F2 | キャレット & 候補ウィンドウ位置制御 | `Window.ime_position` を更新し、キャレットと OS 候補ウィンドウがフィールド上で正しく位置合わせされる。                 |
| F3 | フォント指定 (エンティティ単位)   | 各入力フィールドは **TextFont.font** に指定されたフォントで描画。グローバル設定は持たない。                          |
| F4 | フォントメトリクス取得         | F3 で指定されたフォントから **advance width** を取得し、キャレット位置を正確に計算できる。                         |
| F5 | Undo / Redo         | ⌘+Z で Undo、⇧⌘+Z または ⌘+Y で Redo。履歴深度はデフォルト 64 ステップ。                               |
| F6 | 改行対応 (複数行)          | `Enter` で改行が挿入され、複数行レイアウトでもキャレット・Preedit がずれないこと。スクロールは未対応で可。                    |

## 4. 非機能要件 (N)

| ID | 要件      | 詳細                                     |
| -- | ------- | -------------------------------------- |
| N1 | パフォーマンス | 60 FPS、1 万文字・20 行程度で 0.3 ms/frame 以内。  |
| N2 | メモリ     | テキストバッファ 1 万文字で ≤ 1 MiB。               |
| N3 | テスト     | ユニットテスト 80%+、headless e2e で基本入力シナリオ検証。 |
| N4 | ドキュメント  | README & API Docs を cargo doc で生成。     |
| N5 | ライセンス   | MIT / Apache‑2.0 デュアルライセンス。            |

## 5. API 概要

### 5.1 使用方法 (例)

```rust
use bevy::prelude::*;
use bevy_text_input_plus::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugin(ImeTextInputPlusPlugin) // プラグイン入口
        .add_startup_system(setup)
        .run();
}

fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    commands.spawn(InputImeBundle {
        input_ime: InputIme::default(),
        text2d: Text2d::new("") ,
        text_font: TextFont {
            font: assets.load("fonts/NotoSansJP-Regular.otf"),
            font_size: 18.0,
            ..default()
        },
        text_layout: TextLayout::new_with_justify(Justify::Left),
        // 省略可能: TextColor, Transform など
        ..default()
    });
}
```

### 5.2 `InputImeBundle` 定義例

```rust
#[derive(Bundle, Default)]
pub struct InputImeBundle {
    pub input_ime: InputIme,
    pub text2d: Text2d,
    pub text_font: TextFont,
    pub text_layout: TextLayout,
    pub text_color: TextColor,
    pub transform: Transform,
    pub global_transform: GlobalTransform,
}
```

> **注意:** `Text2dBundle` は 0.15 で廃止されたため使用しません。

## 6. 開発タスク分割 (概要)

1. **イベント統合レイヤ** – IME & Keyboard イベントを `InputIme` に集約。
2. **Text2d 描画拡張** – キャレットおよび Preedit テキストのオーバーレイ描画。
3. **フォントメトリクス抽象化** – cosmic‑text / fontdue をラップし advance width 取得。
4. **Undo/Redo バッファ** – Rope 構造 + ヒストリースタック実装。
5. **フォーカス管理** – `InputFocus` と連携（クリック/Tab 切替）。
6. **複数行レイアウト** – 改行挿入と行折返しロジック。
7. **CI (macOS)** – GitHub Actions (macOS 14) で e2e テスト。
8. **ドキュメント & サンプル** – `examples/multiline_mac.rs` など。

## 7. 疑問点 / 今後の検討 (v0.2+)

| No | 内容                      | 対応フェーズ  |
| -- | ----------------------- | ------- |
| 1  | **選択・コピー＆ペースト**         | v0.2 以降 |
| 2  | **マウスドラッグ選択**           | v0.2 以降 |
| 3  | **ショートカット拡充**           | v0.2 以降 |
| 4  | **macOS バージョン下限** の正式決定 | v0.2    |
| 5  | **Web/モバイル API 互換** 方針  | v0.3+   |

---

**参考:** Bevy 公式マイグレーションガイドで Text2dBundle が削除された旨 【L360-L364】、および `examples/2d/text2d.rs` の実装例では個別コンポーネントを spawn している 【L1-L1】。
