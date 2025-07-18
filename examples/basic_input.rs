//! シンプルなテキスト入力フィールドの例

use bevy::prelude::*;
use bevy_text_input_plus::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(ImeTextInputPlusPlugin::default())
        .add_systems(Startup, setup)
        .add_systems(Update, update_ime_state)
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
        Transform::from_xyz(0.0, 100.0, 0.0),
    ));

    // メインのテキスト入力フィールド
    commands.spawn((
        InputImeBundle::single_line("")
            .with_font(font.clone())
            .with_font_size(32.0)
            .with_color(Color::WHITE)
            .with_position(Vec3::new(0.0, 0.0, 0.0))
            .with_max_chars(100),
        TextInputFocus, // 初期フォーカス
    ));
}

/// IME状態を管理するシステム
fn update_ime_state(
    focused_fields: Query<&InputIme, With<TextInputFocus>>,
    mut window_query: Query<&mut Window>,
) {
    if let Ok(mut window) = window_query.single_mut() {
        // フォーカスされたフィールドがある場合はIMEを有効にする
        let has_focus = !focused_fields.is_empty();
        window.ime_enabled = has_focus;
        
        // 簡単なIME位置設定（画面中央）
        if has_focus {
            window.ime_position = Vec2::new(400.0, 300.0);
        }
    }
}

