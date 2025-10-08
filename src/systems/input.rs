use crate::components::{
    ImePreEditState, InputIme, InputImeSettings, InputImeState, TextInputFocus,
};
use bevy::{
    input::keyboard::{Key, KeyboardInput},
    prelude::*,
    window::Ime,
};

/// キーボード入力処理システム
/// Required Componentsにより、InputImeは自動的に必要なコンポーネントを含む
pub fn keyboard_input_system(
    mut events: MessageReader<KeyboardInput>,
    mut query: Query<(&InputIme, &mut InputImeState, &InputImeSettings), With<TextInputFocus>>,
) {
    for event in events.read() {
        // キーが押された時のみ処理
        if !event.state.is_pressed() {
            continue;
        }

        for (_input_ime, mut state, settings) in query.iter_mut() {
            // IMEプリエディット中は通常の入力を無視
            if state.preedit_state().is_some() {
                continue;
            }

            match (&event.logical_key, &event.text) {
                // Backspace キー
                (Key::Backspace, _) => {
                    if state.cursor_pos() > 0 {
                        state.delete_char_before_cursor(settings);
                    }
                }

                // 矢印キー
                (Key::ArrowLeft, _) => {
                    state.move_cursor_left();
                }
                (Key::ArrowRight, _) => {
                    state.move_cursor_right();
                }
                (Key::ArrowUp, _) => {
                    state.move_cursor_up(settings);
                }
                (Key::ArrowDown, _) => {
                    state.move_cursor_down(settings);
                }

                // Deleteキー
                (Key::Delete, _) => {
                    state.delete_char_after_cursor(settings);
                }

                // Home/Endキー
                (Key::Home, _) => {
                    state.move_cursor_to_line_start(settings);
                }
                (Key::End, _) => {
                    state.move_cursor_to_line_end(settings);
                }

                // Enterキー（改行）
                (Key::Enter, _) => {
                    if settings.multiline {
                        state.insert_str("\n", settings);
                    }
                }

                // 通常の文字入力
                (_, Some(inserted_text)) => {
                    // 制御文字フィルタリング
                    if inserted_text.chars().all(is_printable_char) {
                        state.insert_str(inserted_text, settings);
                    }
                }

                _ => {}
            }
        }
    }
}

/// IMEイベント処理システム
/// Required Componentsにより、InputImeは自動的に必要なコンポーネントを含む
pub fn ime_event_system(
    mut events: MessageReader<Ime>,
    mut query: Query<(&InputIme, &mut InputImeState, &InputImeSettings), With<TextInputFocus>>,
) {
    for event in events.read() {
        for (_input_ime, mut state, settings) in query.iter_mut() {
            match event {
                Ime::Preedit { value, cursor, .. } => {
                    // プリエディット状態を更新
                    let preedit_state = if value.is_empty() {
                        None
                    } else {
                        Some(ImePreEditState {
                            text: value.clone(),
                            cursor: cursor.clone(),
                        })
                    };
                    state.set_preedit_state(preedit_state);
                }

                Ime::Commit { value, .. } => {
                    // プリエディット状態をクリア
                    state.set_preedit_state(None);

                    // 確定されたテキストを挿入
                    if !value.is_empty() {
                        state.insert_str(value, settings);
                    }
                }

                Ime::Enabled { .. } => {
                    // IME有効化された
                }

                Ime::Disabled { .. } => {
                    // IME無効化された
                    state.set_preedit_state(None);
                }
            }
        }
    }
}

/// 印刷可能文字かどうかを判定するヘルパー関数
fn is_printable_char(chr: char) -> bool {
    let is_in_private_use_area = ('\u{e000}'..='\u{f8ff}').contains(&chr)
        || ('\u{f0000}'..='\u{ffffd}').contains(&chr)
        || ('\u{100000}'..='\u{10fffd}').contains(&chr);

    !is_in_private_use_area && !chr.is_ascii_control()
}
