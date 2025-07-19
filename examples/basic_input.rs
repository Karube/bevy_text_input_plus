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

fn setup(
    mut commands: Commands, 
    asset_server: Res<AssetServer>,
) {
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
        Transform::from_xyz(0.0, 100.0, 0.0),
    ));

    // メインのテキスト入力フィールド（デフォルトの境界線付き）
    let (bundle, border) = InputImeBundle::single_line("")
        .with_font(font.clone())
        .with_font_size(32.0)
        .with_color(Color::WHITE)
        .with_position(Vec3::new(0.0, 0.0, 0.0))
        .with_max_chars(100)
        .with_default_border();
        
    commands.spawn((
        bundle,
        border,
        TextInputFocus, // 初期フォーカス
    ));
}

