use bevy::prelude::*;
use bevy::input::keyboard::{Key, KeyboardInput};
use crate::components::{InputIme, TextInputFocus};

/// フォーカス管理システム（マウスクリックによるフォーカス切り替え）
pub fn focus_system(
    mut commands: Commands,
    mouse_input: Res<ButtonInput<MouseButton>>,
    mut windows: Query<&mut Window>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    mut input_fields: ParamSet<(
        Query<(Entity, &mut InputIme, &Transform), Without<TextInputFocus>>,
        Query<(Entity, &mut InputIme, &Transform), With<TextInputFocus>>,
    )>,
) {
    // マウスクリックでフォーカス切り替え
    if mouse_input.just_pressed(MouseButton::Left) {
        if let Ok(mut window) = windows.single_mut() {
            if let Some(cursor_pos) = window.cursor_position() {
                let mut new_focus: Option<Entity> = None;
                
                // カメラ情報を取得
                if let Ok((camera, camera_transform)) = cameras.single() {
                    // スクリーン座標をワールド座標に変換
                    if let Ok(world_pos) = camera.viewport_to_world_2d(camera_transform, cursor_pos) {
                        // 既存のフォーカスを解除
                        for (entity, mut input_ime, _) in input_fields.p1().iter_mut() {
                            input_ime.set_focus(false);
                            commands.entity(entity).remove::<TextInputFocus>();
                        }
                        
                        // 新しいフォーカスを探す
                        for (entity, mut input_ime, transform) in input_fields.p0().iter_mut() {
                            if is_point_in_text_bounds(world_pos, transform) {
                                input_ime.set_focus(true);
                                commands.entity(entity).insert(TextInputFocus);
                                new_focus = Some(entity);
                                break;
                            }
                        }
                        
                        // IMEの有効化
                        if new_focus.is_some() {
                            window.ime_enabled = true;
                            window.ime_position = cursor_pos;
                        } else {
                            window.ime_enabled = false;
                        }
                    }
                }
            }
        }
    }
}

/// Tab キーによるフォーカス切り替えシステム
pub fn tab_focus_system(
    mut commands: Commands,
    mut keyboard_input: EventReader<KeyboardInput>,
    mut input_fields: ParamSet<(
        Query<(Entity, &mut InputIme), Without<TextInputFocus>>,
        Query<(Entity, &mut InputIme), With<TextInputFocus>>,
    )>,
    mut windows: Query<&mut Window>,
) {
    for event in keyboard_input.read() {
        if event.state.is_pressed() {
            match &event.logical_key {
                Key::Tab => {
                    // 現在のフォーカスを解除
                    let mut current_focused = None;
                    for (entity, mut input_ime) in input_fields.p1().iter_mut() {
                        input_ime.set_focus(false);
                        commands.entity(entity).remove::<TextInputFocus>();
                        current_focused = Some(entity);
                    }

                    // 全てのフィールドを収集
                    let mut all_fields: Vec<Entity> = input_fields.p0().iter().map(|(e, _)| e).collect();
                    
                    // 現在フォーカスされていたフィールドも追加
                    if let Some(current) = current_focused {
                        all_fields.push(current);
                    }
                    
                    // エンティティIDでソート（予測可能な順序にするため）
                    all_fields.sort_by_key(|e| e.index());
                    
                    if !all_fields.is_empty() {
                        // 次のフィールドを見つける
                        let next_index = if let Some(current) = current_focused {
                            let current_pos = all_fields.iter().position(|&e| e == current).unwrap_or(0);
                            (current_pos + 1) % all_fields.len()
                        } else {
                            0
                        };
                        
                        let next_entity = all_fields[next_index];
                        
                        // 新しいフォーカスを設定
                        if let Ok((_, mut input_ime)) = input_fields.p0().get_mut(next_entity) {
                            input_ime.set_focus(true);
                            commands.entity(next_entity).insert(TextInputFocus);
                        }
                        
                        // IMEを有効化
                        if let Ok(mut window) = windows.single_mut() {
                            window.ime_enabled = true;
                            // IME位置は ime_position_system で動的に更新される
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

/// 初期フォーカス設定時のIME初期化システム
pub fn initialize_ime_for_focused_fields(
    focused_fields: Query<&InputIme, With<TextInputFocus>>,
    mut windows: Query<&mut Window>,
) {
    if let Ok(mut window) = windows.single_mut() {
        let has_focus = !focused_fields.is_empty();
        if has_focus {
            window.ime_enabled = true;
        }
    }
}

/// 点がテキストフィールドの境界内にあるかチェック
fn is_point_in_text_bounds(point: Vec2, transform: &Transform) -> bool {
    // テキストの実際の境界を計算する
    let pos = transform.translation.truncate();
    
    // フォントサイズに基づいて境界を計算
    // 実際の実装では、テキストの幅と高さを正確に計算すべき
    let estimated_width = 200.0; // 仮の幅
    let estimated_height = 30.0; // 仮の高さ
    
    let half_width = estimated_width / 2.0;
    let half_height = estimated_height / 2.0;
    
    point.x >= pos.x - half_width
        && point.x <= pos.x + half_width
        && point.y >= pos.y - half_height
        && point.y <= pos.y + half_height
}

/// フォーカス外クリック時の処理
pub fn unfocus_system(
    mut commands: Commands,
    mouse_input: Res<ButtonInput<MouseButton>>,
    mut windows: Query<&mut Window>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    mut focused_fields: Query<(Entity, &mut InputIme, &Transform), With<TextInputFocus>>,
) {
    if mouse_input.just_pressed(MouseButton::Left) {
        if let Ok(window) = windows.single() {
            if let Some(cursor_pos) = window.cursor_position() {
                if let Ok((camera, camera_transform)) = cameras.single() {
                    if let Ok(world_pos) = camera.viewport_to_world_2d(camera_transform, cursor_pos) {
                        // フォーカスされているフィールドがクリックされたかチェック
                        let mut clicked_focused_field = false;
                        
                        for (_, _, transform) in focused_fields.iter() {
                            if is_point_in_text_bounds(world_pos, transform) {
                                clicked_focused_field = true;
                                break;
                            }
                        }
                        
                        // フォーカスされているフィールド以外をクリックした場合、フォーカスを解除
                        if !clicked_focused_field {
                            for (entity, mut input_ime, _) in focused_fields.iter_mut() {
                                input_ime.set_focus(false);
                                commands.entity(entity).remove::<TextInputFocus>();
                            }
                            
                            // IMEを無効化
                            if let Ok(mut window) = windows.single_mut() {
                                window.ime_enabled = false;
                            }
                        }
                    }
                }
            }
        }
    }
}