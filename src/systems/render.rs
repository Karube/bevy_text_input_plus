use crate::components::{CursorBlink, InputImeState, PreeditUnderline, TextInputFocus};
use crate::font_metrics::{FontMetricsResource, TextLayoutInfo};
use crate::CursorBlinkConfig;
use bevy::prelude::*;

/// テキストレンダリングシステム
/// Required Componentsにより、InputImeは自動的にText2d、InputImeStateを含む
pub fn text_render_system(
    mut query: Query<(&InputImeState, &mut Text2d)>,
    _font_metrics: Res<FontMetricsResource>,
) {
    for (state, mut text_2d) in query.iter_mut() {
        // 表示テキストを構築
        let display_text = build_display_text(state);

        // テキストが変更されている場合のみ更新
        if **text_2d != display_text {
            **text_2d = display_text;
        }
        // InputImeFontからの同期処理削除（不要になる）
    }
}

/// カーソルレンダリングシステム（初期化時のみカーソルを作成）
/// Required Componentsにより、InputImeは自動的にTransform、TextFont、TextLayoutを含む
pub fn cursor_init_system(
    mut commands: Commands,
    input_query: Query<
        (
            Entity,
            &InputImeState,
            &Transform,
            &TextFont,
            &TextLayout,
            &bevy::text::TextBounds,
            &bevy::sprite::Anchor,
            Option<&TextColor>,
            Option<&crate::components::CursorColor>,
        ),
        (With<TextInputFocus>, Added<TextInputFocus>),
    >,
    font_metrics: Res<FontMetricsResource>,
    blink_config: Res<CursorBlinkConfig>,
) {
    for (
        field_entity,
        state,
        text_transform,
        text_font,
        text_layout,
        text_bounds,
        _anchor,
        text_color,
        cursor_color,
    ) in input_query.iter()
    {
        // カーソル位置を計算（テキスト配置を考慮）
        let cursor_pos = calculate_cursor_position_with_layout_and_bounds(
            state,
            text_font,
            text_layout,
            Some(text_bounds),
            &font_metrics,
        );

        // カーソルを作成
        let cursor_world_pos = Vec3::new(
            text_transform.translation.x + cursor_pos.x,
            text_transform.translation.y + cursor_pos.y,
            text_transform.translation.z + 0.1, // テキストより少し前面に表示
        );

        // カーソル色を決定（カスタム色 > テキスト色 > デフォルトの白色）
        let cursor_sprite_color = if let Some(custom_color) = cursor_color {
            custom_color
                .0
                .unwrap_or_else(|| text_color.map(|c| c.0).unwrap_or(Color::WHITE))
        } else {
            text_color.map(|c| c.0).unwrap_or(Color::WHITE)
        };

        let _cursor = commands
            .spawn((
                Sprite {
                    color: cursor_sprite_color,
                    custom_size: Some(Vec2::new(2.0, text_font.font_size)),
                    ..default()
                },
                Transform::from_translation(cursor_world_pos),
                GlobalTransform::default(),
                Visibility::Visible,
                InheritedVisibility::default(),
                ViewVisibility::default(),
                CursorBlink {
                    timer: {
                        let mut timer =
                            Timer::from_seconds(blink_config.interval, TimerMode::Repeating);
                        timer.reset(); // タイマーを確実にリセット
                        timer
                    },
                    visible: true,
                },
                crate::components::CursorForField(field_entity), // フィールドとの関連付け
            ))
            .id();
    }
}

/// カーソル位置更新システム（毎フレーム位置のみ更新）
/// Required Componentsにより、InputImeは自動的にTransform、TextFont、TextLayoutを含む
pub fn cursor_update_system(
    mut cursor_query: Query<
        (&mut Transform, &crate::components::CursorForField),
        (With<CursorBlink>, Without<TextInputFocus>),
    >,
    input_query: Query<
        (
            Entity,
            &InputImeState,
            &Transform,
            &TextFont,
            &TextLayout,
            &bevy::text::TextBounds,
            &bevy::sprite::Anchor,
        ),
        (With<TextInputFocus>, Changed<InputImeState>),
    >,
    font_metrics: Res<FontMetricsResource>,
) {
    for (mut cursor_transform, cursor_for_field) in cursor_query.iter_mut() {
        // 関連するテキストフィールドを検索
        if let Ok((_entity, state, text_transform, text_font, text_layout, text_bounds, _anchor)) =
            input_query.get(cursor_for_field.0)
        {
            // カーソル位置を計算
            let cursor_pos = calculate_cursor_position_with_layout_and_bounds(
                state,
                text_font,
                text_layout,
                Some(text_bounds),
                &font_metrics,
            );

            // カーソル位置を更新
            cursor_transform.translation = Vec3::new(
                text_transform.translation.x + cursor_pos.x,
                text_transform.translation.y + cursor_pos.y,
                text_transform.translation.z + 0.1,
            );
        }
    }
}

/// カーソル削除システム（フォーカスが外れたフィールドのカーソルを削除）
/// Required Componentsにより、InputImeは自動的に必要なコンポーネントを含む
pub fn cursor_cleanup_system(
    mut commands: Commands,
    cursor_query: Query<(Entity, &crate::components::CursorForField), With<CursorBlink>>,
    input_query: Query<Entity, With<TextInputFocus>>,
) {
    for (cursor_entity, cursor_for_field) in cursor_query.iter() {
        // 関連するフィールドがフォーカスを失った場合、カーソルを削除
        if input_query.get(cursor_for_field.0).is_err() {
            commands.entity(cursor_entity).despawn();
        }
    }
}

/// カーソル点滅システム（フォーカスされたフィールドのカーソルのみ点滅）
pub fn cursor_blink_system(
    mut cursor_query: Query<(
        &mut CursorBlink,
        &mut Visibility,
        &crate::components::CursorForField,
    )>,
    input_query: Query<Entity, With<TextInputFocus>>,
    time: Res<Time>,
) {
    for (mut cursor_blink, mut visibility, cursor_for_field) in cursor_query.iter_mut() {
        // 関連するフィールドがフォーカスされている場合のみ点滅
        if input_query.get(cursor_for_field.0).is_ok() {
            cursor_blink.timer.tick(time.delta());

            if cursor_blink.timer.just_finished() {
                cursor_blink.visible = !cursor_blink.visible;
                *visibility = if cursor_blink.visible {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
            }
        } else {
            // フォーカスされていない場合は常に非表示
            *visibility = Visibility::Hidden;
            cursor_blink.visible = false;
        }
    }
}

/// フォーカス変更時にカーソルの表示をリセットするシステム
pub fn cursor_focus_reset_system(
    mut cursor_query: Query<
        (
            &mut CursorBlink,
            &mut Visibility,
            &crate::components::CursorForField,
        ),
        Changed<CursorBlink>,
    >,
    input_query: Query<Entity, Added<TextInputFocus>>,
) {
    // 新しくフォーカスされたフィールドがある場合
    if let Ok(focused_entity) = input_query.single() {
        for (mut cursor_blink, mut visibility, cursor_for_field) in cursor_query.iter_mut() {
            if cursor_for_field.0 == focused_entity {
                // フォーカスされたフィールドのカーソルを表示してタイマーをリセット
                cursor_blink.visible = true;
                cursor_blink.timer.reset();
                *visibility = Visibility::Visible;
            }
        }
    }
}

/// 表示用テキストを構築
fn build_display_text(state: &InputImeState) -> String {
    let text = state.text();
    let cursor_pos = state.cursor_pos();

    // IMEプリエディット中のテキストを追加
    if let Some(preedit_state) = state.preedit_state() {
        // カーソル位置でテキストを分割
        let chars: Vec<char> = text.chars().collect();
        let before: String = chars.iter().take(cursor_pos).collect();
        let after: String = chars.iter().skip(cursor_pos).collect();

        // 確定テキスト + プリエディットテキスト + 残りのテキスト
        format!("{}{}{}", before, preedit_state.text, after)
    } else {
        text.to_string()
    }
}

/// カーソル位置を計算（テキスト配置とTextBoundsを考慮）
fn calculate_cursor_position_with_layout_and_bounds(
    state: &InputImeState,
    text_font: &TextFont,
    text_layout: &TextLayout,
    text_bounds: Option<&bevy::text::TextBounds>,
    font_metrics: &FontMetricsResource,
) -> Vec3 {
    let text = state.text();
    let mut cursor_pos = state.cursor_pos();

    // preedit状態の場合、カーソル位置をpreeditテキストの後に調整
    let display_text = if let Some(preedit_state) = state.preedit_state() {
        // preeditテキストが挿入された後のカーソル位置
        cursor_pos += preedit_state.text.chars().count();
        build_display_text(state)
    } else {
        text.to_string()
    };

    // 空文字の場合の初期位置（preeditテキストも考慮）（Anchor::Centerを前提）
    if display_text.is_empty() {
        if let Some(bounds) = text_bounds {
            let bounds_width = bounds.width.unwrap_or(0.0);
            let x = match text_layout.justify {
                JustifyText::Left => {
                    // 左揃え: Anchor::Centerなので境界の左端から中央へのオフセットを引く
                    -bounds_width / 2.0
                }
                JustifyText::Center => 0.0, // 中央（Anchor::Centerと一致）
                JustifyText::Right => bounds_width / 2.0, // 右端（Anchor::Centerからの右端オフセット）
                JustifyText::Justified => -bounds_width / 2.0, // 左端
            };

            // Y座標: 空テキストの場合、TextBoundsの上端に合わせる（Anchor::Centerを考慮）
            let line_height = font_metrics.metrics().line_height(text_font.font_size);
            let bounds_height = bounds.height.unwrap_or(line_height);
            let y = bounds_height / 2.0 - line_height * 0.5; // テキスト中央付近に調整

            return Vec3::new(x, y, 0.1);
        } else {
            // TextBoundsがない場合（レガシー対応）
            // 注意: この分岐は新しい実装では使用されなくなる予定
            return Vec3::new(0.0, 0.0, 0.1);
        }
    }

    let layout_info =
        TextLayoutInfo::calculate(&display_text, text_font.font_size, font_metrics.metrics());

    // カーソルがある行と行内オフセットを取得
    let line_index = layout_info.char_pos_to_line(cursor_pos);
    let line_offset = layout_info.char_pos_to_line_offset(cursor_pos);

    // 行の開始位置を取得
    let line_start = layout_info.line_starts[line_index];
    let line_text: String = display_text
        .chars()
        .skip(line_start)
        .take(line_offset)
        .collect();

    // X座標を計算
    let text_width = font_metrics
        .metrics()
        .measure_text_width(&line_text, text_font.font_size);

    // 行全体のテキストを取得（中央揃えと右揃えで必要）
    let full_line_text: String = if line_index + 1 < layout_info.line_starts.len() {
        let line_end = layout_info.line_starts[line_index + 1] - 1; // 改行文字を除く
        let line_length = if line_end > line_start {
            line_end - line_start
        } else {
            0
        };
        display_text
            .chars()
            .skip(line_start)
            .take(line_length)
            .collect()
    } else {
        display_text.chars().skip(line_start).collect()
    };
    let full_line_width = font_metrics
        .metrics()
        .measure_text_width(&full_line_text, text_font.font_size);

    // テキスト配置に応じてX座標を計算（Anchor::Centerを前提）
    let x = if let Some(bounds) = text_bounds {
        let bounds_width = bounds.width.unwrap_or(0.0);
        let calculated_x = match text_layout.justify {
            JustifyText::Left => {
                // 左揃え: Anchor::Centerなので、境界の左端から中央へのオフセットを引く
                -bounds_width / 2.0 + text_width
            }
            JustifyText::Center => {
                // 中央揃え（TextBounds内）: 中央から行の中央位置を計算
                -full_line_width / 2.0 + text_width
            }
            JustifyText::Right => {
                // 右揃え: 境界の右端から中央へのオフセット、そこから行全体の幅を引いてテキスト幅分右に移動
                bounds_width / 2.0 - full_line_width + text_width
            }
            JustifyText::Justified => {
                // Justified: 左揃えと同様（ワード間隔は自動調整される）
                -bounds_width / 2.0 + text_width
            }
        };
        calculated_x
    } else {
        // TextBoundsがない場合（レガシー対応）
        // 注意: この分岐は新しい実装では使用されなくなる予定
        // レガシーな動作では、TextBoundsなしで予測不可能な結果になる可能性がある
        let calculated_x = match text_layout.justify {
            JustifyText::Left => text_width,
            JustifyText::Center => {
                // 注意: この動作はBevyの内部レンダリングと一致しない可能性がある
                -full_line_width / 2.0 + text_width
            }
            JustifyText::Right => {
                // 注意: この動作はBevyの内部レンダリングと一致しない可能性がある
                -full_line_width + text_width
            }
            JustifyText::Justified => text_width,
        };
        calculated_x
    };

    // Y座標（Bevyのtext2d表示位置に正確に合わせる）
    let line_height = font_metrics.metrics().line_height(text_font.font_size);
    let total_height = layout_info.line_count as f32 * line_height;

    let y = if let Some(bounds) = text_bounds {
        let bounds_height = bounds.height.unwrap_or(total_height);

        // TextBoundsがある場合: 上揃えでテキストが配置される
        // Anchor::Centerなので、境界の上端からの計算
        let vertical_offset =
            bounds_height / 2.0 - (line_index as f32 * line_height) - line_height * 0.5;
        vertical_offset
    } else {
        // TextBoundsがない場合: Anchor::Centerでテキスト全体が中央配置
        -(line_index as f32 * line_height) + line_height * 0.1
    };

    Vec3::new(x, y, 0.1) // Z座標は少し前面に配置
}

/// IME候補ウィンドウの位置更新システム
/// Required Componentsにより、InputImeは自動的にTransform、TextFont、TextLayoutを含む
pub fn ime_position_system(
    input_query: Query<
        (
            &InputImeState,
            &Transform,
            &TextFont,
            &TextLayout,
            &bevy::text::TextBounds,
            &bevy::sprite::Anchor,
        ),
        With<TextInputFocus>,
    >,
    font_metrics: Res<FontMetricsResource>,
    mut windows: Query<&mut Window>,
    cameras: Query<(&Camera, &GlobalTransform)>,
) {
    if let Ok(mut window) = windows.single_mut() {
        if window.ime_enabled {
            for (state, text_transform, text_font, text_layout, text_bounds, _anchor) in
                input_query.iter()
            {
                // カーソル位置を計算（テキスト配置を考慮）
                let cursor_pos = calculate_cursor_position_with_layout_and_bounds(
                    state,
                    text_font,
                    text_layout,
                    Some(text_bounds),
                    &font_metrics,
                );

                // ワールド座標からスクリーン座標に変換
                if let Ok((camera, camera_transform)) = cameras.single() {
                    let world_cursor_pos = Vec3::new(
                        text_transform.translation.x + cursor_pos.x,
                        text_transform.translation.y + cursor_pos.y,
                        0.0,
                    );

                    if let Ok(screen_pos) =
                        camera.world_to_viewport(camera_transform, world_cursor_pos)
                    {
                        // IME候補ウィンドウを文字の高さの1/3分下にオフセット
                        let font_height_offset = text_font.font_size / 3.0;
                        window.ime_position =
                            Vec2::new(screen_pos.x, screen_pos.y + font_height_offset);
                    }
                }
            }
        }
    }
}

/// プリエディットテキストのアンダーライン表示システム
/// Required Componentsにより、InputImeは自動的にTransform、TextFontを含む
pub fn preedit_underline_system(
    mut commands: Commands,
    input_query: Query<(Entity, &InputImeState, &Transform, &TextFont), With<TextInputFocus>>,
    _font_metrics: Res<FontMetricsResource>,
    mut underline_query: Query<
        (Entity, &mut Transform, &mut Sprite, &mut Visibility),
        (With<PreeditUnderline>, Without<TextInputFocus>),
    >,
) {
    // 既存のアンダーラインを非表示にする
    for (_, _, _, mut visibility) in underline_query.iter_mut() {
        *visibility = Visibility::Hidden;
    }

    for (_entity, state, text_transform, text_font) in input_query.iter() {
        if let Some(preedit_state) = state.preedit_state() {
            if !preedit_state.text.is_empty() {
                // カーソル位置までの幅を計算
                let text_before_cursor: String =
                    state.text().chars().take(state.cursor_pos()).collect();
                let mut start_x = 0.0;
                for ch in text_before_cursor.chars() {
                    if ch.is_ascii() {
                        start_x += text_font.font_size * 0.6;
                    } else {
                        start_x += text_font.font_size * 1.0;
                    }
                }

                // プリエディットテキストの幅を計算
                let mut preedit_width = 0.0;
                for ch in preedit_state.text.chars() {
                    if ch.is_ascii() {
                        preedit_width += text_font.font_size * 0.6;
                    } else {
                        preedit_width += text_font.font_size * 1.0;
                    }
                }

                // アンダーライン用のスプライトを作成
                let _underline_entity = commands
                    .spawn((
                        Sprite {
                            color: Color::WHITE,
                            custom_size: Some(Vec2::new(preedit_width, 2.0)),
                            ..default()
                        },
                        Transform::from_translation(Vec3::new(
                            text_transform.translation.x + start_x + preedit_width * 0.5,
                            text_transform.translation.y - text_font.font_size * 0.4,
                            0.05,
                        )),
                        Visibility::Visible,
                        PreeditUnderline,
                    ))
                    .id();

                // 独立したエンティティとして作成（親子関係を作らない）
                // commands.entity(entity).add_child(underline_entity);
            }
        }
    }
}
