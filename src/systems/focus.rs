use bevy::prelude::*;
use bevy::input::keyboard::{Key, KeyboardInput};
use crate::components::{InputIme, TextInputFocus, TextFieldBorder};

/// フォーカス管理システム（マウスクリックによるフォーカス切り替え）
pub fn focus_system(
    mut commands: Commands,
    mouse_input: Res<ButtonInput<MouseButton>>,
    mut windows: Query<&mut Window>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    mut all_input_fields: Query<(Entity, &mut InputIme, &Transform, Option<&TextInputFocus>, Option<&TextFieldBorder>)>,
) {
    // マウスクリックでフォーカス切り替え
    if mouse_input.just_pressed(MouseButton::Left) {
        if let Ok(mut window) = windows.single_mut() {
            if let Some(cursor_pos) = window.cursor_position() {
                let mut new_focus: Option<Entity> = None;
                let mut clicked_on_focused = false;
                
                // カメラ情報を取得
                if let Ok((camera, camera_transform)) = cameras.single() {
                    // スクリーン座標をワールド座標に変換
                    if let Ok(world_pos) = camera.viewport_to_world_2d(camera_transform, cursor_pos) {
                        // クリックされたフィールドを探す
                        for (entity, _, transform, focus_component, border_config) in all_input_fields.iter() {
                            let in_bounds = is_point_in_text_bounds(world_pos, transform, border_config);
                            
                            if in_bounds {
                                new_focus = Some(entity);
                                // 既にフォーカスされているフィールドをクリックした場合
                                if focus_component.is_some() {
                                    clicked_on_focused = true;
                                }
                                break;
                            }
                        }
                        
                        // フォーカス変更処理
                        if !clicked_on_focused {
                            // 全フィールドのフォーカスを解除
                            for (entity, mut input_ime, _, focus_component, _) in all_input_fields.iter_mut() {
                                input_ime.set_focus(false);
                                if focus_component.is_some() {
                                    commands.entity(entity).remove::<TextInputFocus>();
                                }
                            }
                            
                            // 新しいフォーカスを即座に設定
                            if let Some(focus_entity) = new_focus {
                                commands.entity(focus_entity).insert(TextInputFocus);
                                
                                // 内部状態も即座に更新
                                for (entity, mut input_ime, _, _, _) in all_input_fields.iter_mut() {
                                    if entity == focus_entity {
                                        input_ime.set_focus(true);
                                        break;
                                    }
                                }
                            }
                        }
                        
                        // どのフィールドもクリックされなかった場合、全てのフォーカスを解除
                        if new_focus.is_none() {
                            for (entity, mut input_ime, _, focus_component, _) in all_input_fields.iter_mut() {
                                input_ime.set_focus(false);
                                if focus_component.is_some() {
                                    commands.entity(entity).remove::<TextInputFocus>();
                                }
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

/// 起動時にTextInputFocusコンポーネントを持つエンティティの内部フォーカス状態を初期化
pub fn initialize_focus_state(
    mut focused_fields: Query<&mut InputIme, With<TextInputFocus>>,
    mut windows: Query<&mut Window>,
) {
    let mut has_any_focus = false;
    
    for mut input_ime in focused_fields.iter_mut() {
        input_ime.set_focus(true);
        has_any_focus = true;
    }
    
    // IMEを有効化
    if has_any_focus {
        if let Ok(mut window) = windows.single_mut() {
            window.ime_enabled = true;
        }
    }
}

/// フォーカス状態を確実に同期させるシステム（毎フレーム実行）
pub fn ensure_focus_state(
    mut focused_fields: Query<&mut InputIme, With<TextInputFocus>>,
    mut unfocused_fields: Query<&mut InputIme, Without<TextInputFocus>>,
    mut windows: Query<&mut Window>,
) {
    let mut has_any_focus = false;
    
    // TextInputFocusコンポーネントを持つエンティティは内部フォーカス状態をtrueに
    for mut input_ime in focused_fields.iter_mut() {
        if !input_ime.has_focus() {
            input_ime.set_focus(true);
        }
        has_any_focus = true;
    }
    
    // TextInputFocusコンポーネントを持たないエンティティは内部フォーカス状態をfalseに
    for mut input_ime in unfocused_fields.iter_mut() {
        if input_ime.has_focus() {
            input_ime.set_focus(false);
        }
    }
    
    // IME状態を更新
    if let Ok(mut window) = windows.single_mut() {
        if has_any_focus && !window.ime_enabled {
            window.ime_enabled = true;
        } else if !has_any_focus && window.ime_enabled {
            window.ime_enabled = false;
        }
    }
}

/// 点がテキストフィールドの境界内にあるかチェック
fn is_point_in_text_bounds(point: Vec2, transform: &Transform, border_config: Option<&TextFieldBorder>) -> bool {
    // テキストの実際の境界を計算する
    let pos = transform.translation.truncate();
    
    // 境界線設定があればそのサイズを使用、なければデフォルトサイズ
    let (width, height) = if let Some(border) = border_config {
        if border.enabled {
            (border.width + border.border_thickness, border.height + border.border_thickness)
        } else {
            // 境界線が無効な場合はテキストサイズを推定
            (200.0, 30.0)
        }
    } else {
        // 境界線設定がない場合はデフォルトサイズ
        (404.0, 54.0)
    };
    
    let half_width = width / 2.0;
    let half_height = height / 2.0;
    
    point.x >= pos.x - half_width
        && point.x <= pos.x + half_width
        && point.y >= pos.y - half_height
        && point.y <= pos.y + half_height
}

