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
    // カメラを設定
    commands.spawn(Camera2d);

    // 日本語フォントを読み込み
    let japanese_font = asset_server.load("NotoSansJP-Regular.otf");

    // タイトル
    commands.spawn((
        Text2d::new("Focus Input Example - Tab/Shift+Tabで切り替え"),
        TextFont {
            font: japanese_font.clone(),
            font_size: 20.0,
            ..default()
        },
        TextColor(Color::srgba(0.8, 0.8, 0.8, 1.0)),
        Transform::from_xyz(0.0, 300.0, 0.0),
    ));

    // 1つ目のフィールド: 小さいフォント、左揃え（デフォルトでフォーカス）
    commands.spawn((
        InputIme::focused(),
        bevy::text::TextBounds::new(250.0, 20.0), // 横幅250px、縦幅30pxに設定
        TextFont {
            font: japanese_font.clone(),
            font_size: 16.0,
            ..default()
        },
        InputImeState::with_text("小さいフォント（16px）左揃え"),
        Transform::from_xyz(0.0, 150.0, 0.0),
    ));

    // ラベル1
    commands.spawn((
        Text2d::new("フィールド1: 16px, 左揃え"),
        TextFont {
            font: japanese_font.clone(),
            font_size: 14.0,
            ..default()
        },
        TextColor(Color::srgba(0.6, 0.6, 0.6, 1.0)),
        Transform::from_xyz(0.0, 180.0, 0.0),
    ));

    // 2つ目のフィールド: 中サイズフォント、中央揃え
    let (ime2, _layout2) = InputIme::new();
    commands.spawn((
        ime2,
        TextLayout {
            justify: JustifyText::Center,
            ..default()
        },
        TextFont {
            font: japanese_font.clone(),
            font_size: 24.0,
            ..default()
        },
        InputImeState::with_text("中サイズフォント（24px）中央揃え"),
        Transform::from_xyz(0.0, 50.0, 0.0),
    ));

    // ラベル2
    commands.spawn((
        Text2d::new("フィールド2: 24px, 中央揃え"),
        TextFont {
            font: japanese_font.clone(),
            font_size: 14.0,
            ..default()
        },
        TextColor(Color::srgba(0.6, 0.6, 0.6, 1.0)),
        Transform::from_xyz(0.0, 100.0, 0.0),
    ));

    // 3つ目のフィールド: 大きいフォント、右揃え
    let (ime3, _layout3) = InputIme::new();
    commands.spawn((
        ime3,
        TextLayout {
            justify: JustifyText::Right,
            ..default()
        },
        bevy::text::TextBounds::new(600.0, 50.0), // 横幅250px、縦幅30pxに設定
        TextFont {
            font: japanese_font.clone(),
            font_size: 38.0,
            ..default()
        },
        InputImeState::with_text("大きいフォント（38px）右揃え"),
        Transform::from_xyz(0.0, -60.0, 0.0),
    ));

    // ラベル3
    commands.spawn((
        Text2d::new("フィールド3: 38px, 右揃え"),
        TextFont {
            font: japanese_font.clone(),
            font_size: 14.0,
            ..default()
        },
        TextColor(Color::srgba(0.6, 0.6, 0.6, 1.0)),
        Transform::from_xyz(0.0, -10.0, 0.0),
    ));

    // 操作説明
    commands.spawn((
        Text2d::new("Tab/Shift+Tab: フォーカス切り替え, クリック: 直接選択"),
        TextFont {
            font: japanese_font.clone(),
            font_size: 12.0,
            ..default()
        },
        TextColor(Color::srgba(0.5, 0.5, 0.5, 1.0)),
        Transform::from_xyz(0.0, -150.0, 0.0),
    ));
}
