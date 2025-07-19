//! 複数行テキスト入力フィールドの例（macOS IME対応）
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
use bevy_text_input_plus::prelude::*;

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
    let font = asset_server.load("fonts/NotoSansJP-Regular.ttf");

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
    commands.spawn((
        InputImeBundle::multiline("ここに日本語や英語を入力してください。\nEnterキーで改行できます。\nIME入力もサポートしています。")
            .with_font(font.clone())
            .with_font_size(20.0)
            .with_color(Color::WHITE)
            .with_position(Vec3::new(0.0, 150.0, 0.0))
            .with_max_chars(1000)
            .with_text_alignment(JustifyText::Left),
        MainTextArea,
    ));

    // 小さな複数行フィールド
    commands.spawn((
        InputImeBundle::multiline("短いメモ")
            .with_font(font.clone())
            .with_font_size(16.0)
            .with_color(Color::srgb(0.8, 0.8, 1.0))
            .with_position(Vec3::new(-200.0, 50.0, 0.0))
            .with_max_chars(200),
        SmallTextArea,
    ));

    // 単一行フィールド（比較用）
    commands.spawn((
        InputImeBundle::single_line("単一行フィールド")
            .with_font(font.clone())
            .with_font_size(18.0)
            .with_color(Color::srgb(0.8, 1.0, 0.8))
            .with_position(Vec3::new(200.0, 50.0, 0.0))
            .with_max_chars(50),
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
        TextColor(Color::YELLOW),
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
        TextColor(Color::CYAN),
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
        TextColor(Color::LIME_GREEN),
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
        TextColor(Color::ORANGE),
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
    focused_fields: Query<&InputIme, With<TextInputFocus>>,
    main_area: Query<&InputIme, (With<MainTextArea>, With<TextInputFocus>)>,
    small_area: Query<&InputIme, (With<SmallTextArea>, With<TextInputFocus>)>,
    single_line: Query<&InputIme, (With<SingleLineField>, With<TextInputFocus>)>,
    mut indicator_query: Query<&mut Text2d, With<FocusIndicator>>,
    windows: Query<&Window>,
) {
    if let Ok(mut indicator) = indicator_query.get_single_mut() {
        let field_name = if main_area.get_single().is_ok() {
            "メインテキストエリア"
        } else if small_area.get_single().is_ok() {
            "小さなテキストエリア"
        } else if single_line.get_single().is_ok() {
            "単一行フィールド"
        } else {
            "なし"
        };

        // IME状態も表示
        let ime_enabled = if let Ok(window) = windows.get_single() {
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
    focused_fields: Query<&InputIme, With<TextInputFocus>>,
    mut count_query: Query<&mut Text2d, With<CharacterCount>>,
) {
    if let Ok(mut count) = count_query.get_single_mut() {
        if let Ok(input_ime) = focused_fields.get_single() {
            let current_chars = input_ime.text().chars().count();
            **count = format!("文字数: {}", current_chars);
        } else {
            **count = "文字数: -".to_string();
        }
    }
}

/// カーソル位置の更新システム
fn update_cursor_position(
    focused_fields: Query<&InputIme, With<TextInputFocus>>,
    mut position_query: Query<&mut Text2d, With<CursorPosition>>,
) {
    if let Ok(mut position) = position_query.get_single_mut() {
        if let Ok(input_ime) = focused_fields.get_single() {
            let cursor_pos = input_ime.cursor_pos();
            let text = input_ime.text();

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
