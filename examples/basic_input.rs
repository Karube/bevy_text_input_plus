//! 最もシンプルなテキスト入力フィールドの例
//! Required Components APIの基本動作確認用

use bevy::prelude::*;
use bevy_text_input_plus::{ImeTextInputPlusPlugin, InputIme};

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
    let japanese_font: Handle<Font> = asset_server.load("NotoSansJP-Regular.otf");

    // 説明テキスト
    commands.spawn((
        Text2d::new("最もシンプルなテキスト入力フィールドのテスト"),
        TextFont {
            font: japanese_font.clone(),
            font_size: 20.0,
            ..default()
        },
        TextColor(Color::WHITE),
        Transform::from_xyz(0.0, 100.0, 0.0),
    ));

    // 操作説明
    commands.spawn((
        Text2d::new("クリックして入力開始、日本語入力対応"),
        TextFont {
            font: japanese_font.clone(),
            font_size: 16.0,
            ..default()
        },
        TextColor(Color::srgba(0.8, 0.8, 0.8, 1.0)),
        Transform::from_xyz(0.0, 70.0, 0.0),
    ));

    // 最もシンプルなテキスト入力フィールド（日本語フォント付き、フォーカス有り）
    // TextBoundsは自動的に400px幅で設定される
    commands.spawn((
        InputIme::focused(),
        TextFont {
            font: japanese_font.clone(),
            font_size: 24.0,
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
}
