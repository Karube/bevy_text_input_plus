use bevy::{
    input::keyboard::{Key, KeyboardInput},
    prelude::*,
    window::Ime,
};
use crate::components::{InputIme, ImePreEditState, TextInputFocus};

/// キーボード入力処理システム
pub fn keyboard_input_system(
    mut events: EventReader<KeyboardInput>,
    mut query: Query<&mut InputIme, With<TextInputFocus>>,
) {
    for event in events.read() {
        // キーが押された時のみ処理
        if !event.state.is_pressed() {
            continue;
        }

        for mut input_ime in query.iter_mut() {
            // IMEプリエディット中は通常の入力を無視
            if input_ime.preedit_state().is_some() {
                continue;
            }

            match (&event.logical_key, &event.text) {
                // Backspace キー
                (Key::Backspace, _) => {
                    if input_ime.cursor_pos() > 0 {
                        input_ime.delete_char_before_cursor();
                    }
                }
                
                // 矢印キー
                (Key::ArrowLeft, _) => {
                    input_ime.move_cursor_left();
                }
                (Key::ArrowRight, _) => {
                    input_ime.move_cursor_right();
                }
                
                // 通常の文字入力
                (_, Some(inserted_text)) => {
                    // 制御文字フィルタリング
                    if inserted_text.chars().all(is_printable_char) {
                        input_ime.insert_str(inserted_text);
                    }
                }
                
                _ => {}
            }
        }
    }
}

/// IMEイベント処理システム
pub fn ime_event_system(
    mut events: EventReader<Ime>,
    mut query: Query<&mut InputIme, With<TextInputFocus>>,
) {
    for event in events.read() {
        for mut input_ime in query.iter_mut() {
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
                    input_ime.set_preedit_state(preedit_state);
                }
                
                Ime::Commit { value, .. } => {
                    // プリエディット状態をクリア
                    input_ime.set_preedit_state(None);
                    
                    // 確定されたテキストを挿入
                    if !value.is_empty() {
                        input_ime.insert_str(value);
                    }
                }
                
                Ime::Enabled { .. } => {
                    // IME有効化された
                }
                
                Ime::Disabled { .. } => {
                    // IME無効化された
                    input_ime.set_preedit_state(None);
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