//! シンプルなテキスト入力フィールドの例

use bevy::prelude::*;
use bevy_text_input_plus::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(ImeTextInputPlusPlugin::default())
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    // カメラの設定
    commands.spawn(Camera2d);

    // 日本語フォントの読み込み
    let font: Handle<Font> = asset_server.load("NotoSansJP-Regular.otf");

    // 説明テキスト
    commands.spawn((
        Text2d::new("テキスト入力テスト"),
        TextFont {
            font: font.clone(),
            font_size: 20.0,
            ..default()
        },
        TextColor(Color::WHITE),
        Transform::from_xyz(0.0, 150.0, 0.0),
    ));

    // 1つ目のフィールドの説明
    commands.spawn((
        Text2d::new("フィールド1 (中央揃え): Tabキーで切り替え"),
        TextFont {
            font: font.clone(),
            font_size: 16.0,
            ..default()
        },
        TextColor(Color::srgba(0.8, 0.8, 0.8, 1.0)),
        Transform::from_xyz(0.0, 60.0, 0.0),
    ));

    // 2つ目のフィールドの説明
    commands.spawn((
        Text2d::new("フィールド2 (左揃え風): 緑色の境界線"),
        TextFont {
            font: font.clone(),
            font_size: 16.0,
            ..default()
        },
        TextColor(Color::srgba(0.8, 0.8, 0.8, 1.0)),
        Transform::from_xyz(0.0, -140.0, 0.0),
    ));

    // メインのテキスト入力フィールド（デフォルトの境界線付き、中央揃え）
    let (bundle, border) = InputImeBundle::single_line("")
        .with_font(font.clone())
        .with_font_size(32.0)
        .with_color(Color::WHITE)
        .with_position(Vec3::new(0.0, 0.0, 0.0))
        .with_text_alignment(JustifyText::Center) // 中央揃えを明示的に設定
        .with_max_chars(100)
        .with_default_border();

    commands.spawn((
        bundle,
        border,
        bevy::text::TextBounds::from(Vec2::new(400.0, 40.0)), // TextBoundsを常に設定
        TextInputFocus, // 初期フォーカス
    ));

    // 2つ目のテキスト入力フィールド（左揃え、カスタム境界線）
    let (bundle2, border2) = InputImeBundle::single_line("")
        .with_font(font.clone())
        .with_font_size(24.0)
        .with_color(Color::WHITE)
        .with_position(Vec3::new(0.0, -100.0, 0.0))
        .with_text_alignment(JustifyText::Left) // 左揃えを明示的に設定
        .with_max_chars(50)
        .with_border(
            TextFieldBorder::default()
                .with_size(350.0, 40.0)
                .with_colors(
                    Color::srgba(0.2, 1.0, 0.2, 0.8), // フォーカス時: 緑色
                    Color::srgba(0.8, 0.8, 0.8, 0.6), // 非フォーカス時: グレー
                )
                .with_background(Some(Color::srgba(0.1, 0.1, 0.1, 0.9))),
        );

    commands.spawn((bundle2, border2, bevy::text::TextBounds::from(Vec2::new(340.0, 30.0))));
}
