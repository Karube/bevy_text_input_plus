//! 複数行テキスト入力フィールドの例（macOS IME対応）
//! 新しいRequired Components APIを使用したサンプル
//!
//! この例では、複数行のテキスト入力フィールドを表示し、
//! 日本語などのIME入力、改行処理、Undo/Redo機能を実演します。
//!
//! 使用方法:
//! - テキストフィールドをクリックしてフォーカスを設定
//! - 文字を入力（日本語IME入力もサポート）
//! - Enter キーで改行
//! - Tab キーでフォーカス切り替え
//! - Cmd+Z で Undo、Cmd+Shift+Z で Redo
//! - 矢印キー、Home/End キーでカーソル移動

use bevy::prelude::*;
use bevy_text_input_plus::{
    ImeTextInputPlusPlugin, InputIme, InputImeSettings, InputImeState, TextInputFocus,
};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(ImeTextInputPlusPlugin::default())
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                update_focus_indicator,
                update_character_count,
                update_cursor_position,
            ),
        )
        .run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    // カメラの設定
    commands.spawn(Camera2d);

    // フォントの読み込み（日本語対応フォント）
    let font = asset_server.load("NotoSansJP-Regular.otf");

    // タイトル
    commands.spawn((
        Text2d::new("bevy_text_input_plus - 複数行テキスト入力デモ（macOS IME対応）"),
        TextFont {
            font: font.clone(),
            font_size: 24.0,
            ..default()
        },
        TextColor(Color::WHITE),
        Transform::from_xyz(0.0, 300.0, 0.0),
    ));

    // メインの複数行テキスト入力フィールド
    let (main_ime, main_settings) = InputIme::multiline();
    let text_font_20 = TextFont {
        font: font.clone(),
        font_size: 20.0,
        ..default()
    };
    commands.spawn((
        main_ime,
        main_settings.with_max_chars(1000),
        InputImeState::with_text("ここに日本語や英語を入力してください。\nEnterキーで改行できます。\nIME入力もサポートしています。"),
        text_font_20, // TextFontを明示的に追加
        TextColor(Color::WHITE),
        TextLayout {
            justify: JustifyText::Left,
            ..default()
        },
        Transform::from_xyz(0.0, 150.0, 0.0),
        MainTextArea,
    ));

    // 小さな複数行フィールド
    let (small_ime, small_settings) = InputIme::multiline();
    let text_font_16 = TextFont {
        font: font.clone(),
        font_size: 16.0,
        ..default()
    };
    commands.spawn((
        small_ime,
        small_settings.with_max_chars(200),
        InputImeState::with_text("短いメモ"),
        text_font_16, // TextFontを明示的に追加
        TextColor(Color::srgb(0.8, 0.8, 1.0)),
        Transform::from_xyz(-200.0, 50.0, 0.0),
        SmallTextArea,
    ));

    // 単一行フィールド（比較用）
    let (single_ime, single_state, single_layout) = InputIme::with_text("単一行フィールド");
    let text_font_18 = TextFont {
        font: font.clone(),
        font_size: 18.0,
        ..default()
    };
    commands.spawn((
        single_ime,
        single_state,
        single_layout,
        InputImeSettings::default().with_max_chars(50),
        text_font_18, // TextFontを明示的に追加
        TextColor(Color::srgb(0.8, 1.0, 0.8)),
        Transform::from_xyz(200.0, 50.0, 0.0),
        SingleLineField,
    ));

    // 操作説明
    commands.spawn((
        Text2d::new("操作方法:\n• マウスクリック: フォーカス設定\n• Tab: フォーカス切り替え\n• Enter: 改行（複数行フィールドのみ）\n• Cmd+Z: Undo\n• Cmd+Shift+Z: Redo\n• 矢印キー: カーソル移動\n• Home/End: 行の先頭/末尾へ移動\n• Backspace/Delete: 文字削除"),
        TextFont {
            font: font.clone(),
            font_size: 14.0,
            ..default()
        },
        TextColor(Color::srgb(0.8, 0.8, 0.8)),
        Transform::from_xyz(-300.0, -50.0, 0.0),
    ));

    // ステータス表示
    commands.spawn((
        Text2d::new("フォーカス: なし"),
        TextFont {
            font: font.clone(),
            font_size: 16.0,
            ..default()
        },
        TextColor(Color::srgb(1.0, 1.0, 0.0)),
        Transform::from_xyz(-300.0, -150.0, 0.0),
        FocusIndicator,
    ));

    commands.spawn((
        Text2d::new("文字数: 0 / 0"),
        TextFont {
            font: font.clone(),
            font_size: 16.0,
            ..default()
        },
        TextColor(Color::srgb(0.0, 1.0, 1.0)),
        Transform::from_xyz(-300.0, -180.0, 0.0),
        CharacterCount,
    ));

    commands.spawn((
        Text2d::new("カーソル位置: (0, 0)"),
        TextFont {
            font: font.clone(),
            font_size: 16.0,
            ..default()
        },
        TextColor(Color::srgb(0.0, 1.0, 0.0)),
        Transform::from_xyz(-300.0, -210.0, 0.0),
        CursorPosition,
    ));

    // IME状態表示
    commands.spawn((
        Text2d::new("IME: 無効"),
        TextFont {
            font: font.clone(),
            font_size: 16.0,
            ..default()
        },
        TextColor(Color::srgb(1.0, 0.5, 0.0)),
        Transform::from_xyz(-300.0, -240.0, 0.0),
        ImeStatus,
    ));
}

/// 各フィールドの識別用コンポーネント
#[derive(Component)]
struct MainTextArea;

#[derive(Component)]
struct SmallTextArea;

#[derive(Component)]
struct SingleLineField;

/// UI状態表示用コンポーネント
#[derive(Component)]
struct FocusIndicator;

#[derive(Component)]
struct CharacterCount;

#[derive(Component)]
struct CursorPosition;

#[derive(Component)]
struct ImeStatus;

/// フォーカス状態インジケータの更新システム
fn update_focus_indicator(
    _focused_fields: Query<&InputIme, With<TextInputFocus>>,
    main_area: Query<&InputIme, (With<MainTextArea>, With<TextInputFocus>)>,
    small_area: Query<&InputIme, (With<SmallTextArea>, With<TextInputFocus>)>,
    single_line: Query<&InputIme, (With<SingleLineField>, With<TextInputFocus>)>,
    mut indicator_query: Query<&mut Text2d, With<FocusIndicator>>,
    windows: Query<&Window>,
) {
    if let Ok(mut indicator) = indicator_query.single_mut() {
        let field_name = if main_area.single().is_ok() {
            "メインテキストエリア"
        } else if small_area.single().is_ok() {
            "小さなテキストエリア"
        } else if single_line.single().is_ok() {
            "単一行フィールド"
        } else {
            "なし"
        };

        // IME状態も表示
        let ime_enabled = if let Ok(window) = windows.single() {
            window.ime_enabled
        } else {
            false
        };

        **indicator = format!(
            "フォーカス: {} (IME: {})",
            field_name,
            if ime_enabled { "有効" } else { "無効" }
        );
    }
}

/// 文字数カウンタの更新システム
fn update_character_count(
    focused_fields: Query<&InputImeState, With<TextInputFocus>>,
    mut count_query: Query<&mut Text2d, With<CharacterCount>>,
) {
    if let Ok(mut count) = count_query.single_mut() {
        if let Ok(input_state) = focused_fields.single() {
            let current_chars = input_state.text().chars().count();
            **count = format!("文字数: {}", current_chars);
        } else {
            **count = "文字数: -".to_string();
        }
    }
}

/// カーソル位置の更新システム
fn update_cursor_position(
    focused_fields: Query<&InputImeState, With<TextInputFocus>>,
    mut position_query: Query<&mut Text2d, With<CursorPosition>>,
) {
    if let Ok(mut position) = position_query.single_mut() {
        if let Ok(input_state) = focused_fields.single() {
            let cursor_pos = input_state.cursor_pos();
            let text = input_state.text();

            // 行と列を計算
            let mut line = 0;
            let mut col = 0;

            for (i, ch) in text.chars().enumerate() {
                if i >= cursor_pos {
                    break;
                }
                if ch == '\n' {
                    line += 1;
                    col = 0;
                } else {
                    col += 1;
                }
            }

            **position = format!("カーソル位置: ({}, {})", line + 1, col + 1);
        } else {
            **position = "カーソル位置: -".to_string();
        }
    }
}
