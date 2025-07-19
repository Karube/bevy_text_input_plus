pub mod bundle;
pub mod components;
pub mod font_metrics;
pub mod prelude;
pub mod systems;
pub mod undo_redo;

use bevy::prelude::*;

#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
pub struct RenderSystems;

/// IME対応テキスト入力プラグイン
pub struct ImeTextInputPlusPlugin {
    /// カーソル点滅間隔（秒）
    pub cursor_blink_interval: f32,
}

impl Default for ImeTextInputPlusPlugin {
    fn default() -> Self {
        Self {
            cursor_blink_interval: 0.5,
        }
    }
}

impl Plugin for ImeTextInputPlusPlugin {
    fn build(&self, app: &mut App) {
        // リソースの初期化
        app.init_resource::<font_metrics::FontMetricsResource>();
        
        // システムの追加
        app.add_systems(
            Update,
            (
                // フォーカス管理を最初に実行
                systems::focus::focus_system,
                systems::focus::tab_focus_system,
                systems::focus::unfocus_system,
                // 入力処理を先に実行
                systems::input::keyboard_input_system,
                systems::input::ime_event_system,
            ).chain().before(RenderSystems),
        );
        
        app.add_systems(
            Update,
            (
                // レンダリングを後で実行
                systems::render::text_render_system, // 再度有効化
                systems::render::ime_position_system, // IME候補ウィンドウ位置更新
                // systems::render::cursor_render_system,
                // systems::render::cursor_blink_system,
                // systems::render::preedit_underline_system,
            ).in_set(RenderSystems),
        );
        
        // 起動時のシステム
        app.add_systems(
            Startup,
            systems::render::setup_cursor_blink_system,
        );
        
        // PostStartupでIME初期化
        app.add_systems(
            PostStartup,
            systems::focus::initialize_ime_for_focused_fields,
        );
        
        // カーソル点滅設定を保存
        app.insert_resource(CursorBlinkConfig {
            interval: self.cursor_blink_interval,
        });
    }
}

/// カーソル点滅設定
#[derive(Resource)]
pub struct CursorBlinkConfig {
    pub interval: f32,
}

// 公開API
pub use bundle::*;
pub use components::*;
pub use font_metrics::*;
pub use undo_redo::*;
