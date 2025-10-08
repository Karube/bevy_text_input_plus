use crate::components::{BorderBackground, BorderFrame, InputIme, InputImeFocus, TextFieldBorder};
use bevy::prelude::*;

/// TextBoundsからTextFieldBorderのサイズを自動設定するシステム
pub fn textbounds_to_border_sync_system(
    mut border_query: Query<
        (&mut TextFieldBorder, &bevy::text::TextBounds),
        (With<InputIme>, Changed<bevy::text::TextBounds>),
    >,
) {
    for (mut border, text_bounds) in border_query.iter_mut() {
        // TextBoundsの幅に少しパディングを加えて境界線サイズを設定
        if let Some(width) = text_bounds.width {
            border.width = width + 8.0; // 4px パディング x 2
        }

        // TextBoundsの高さに少しパディングを加えて境界線サイズを設定
        if let Some(height) = text_bounds.height {
            border.height = height + 8.0; // 4px パディング x 2
        } else if border.height <= 54.0 {
            border.height = 54.0; // デフォルトの単一行高さ（TextBounds.heightがNoneの場合）
        }
    }
}

/// 境界線の生成と管理システム
/// Required Componentsにより、InputImeを持つエンティティは自動的に必要なコンポーネントを含む
pub fn border_management_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    // 新しく追加された境界線コンポーネントを持つフィールド
    new_border_fields: Query<(Entity, &TextFieldBorder), (Added<TextFieldBorder>, With<InputIme>)>,
    // 境界線が削除された可能性のあるフィールド
    mut removed_borders: RemovedComponents<TextFieldBorder>,
    // 既存の境界線エンティティ
    background_entities: Query<(Entity, &BorderBackground)>,
    frame_entities: Query<(Entity, &BorderFrame)>,
) {
    // 新しく追加された境界線の処理
    for (field_entity, border_config) in new_border_fields.iter() {
        if border_config.enabled {
            // 背景メッシュを作成
            if let Some(background_color) = border_config.background_color {
                let background_entity = commands
                    .spawn((
                        Mesh2d(
                            meshes.add(Rectangle::new(border_config.width, border_config.height)),
                        ),
                        MeshMaterial2d(materials.add(ColorMaterial::from(background_color))),
                        Transform::from_xyz(0.0, 0.0, -1.0), // テキストの後ろに配置
                        BorderBackground(field_entity),
                    ))
                    .id();

                // 親子関係を設定（オプション）
                commands.entity(field_entity).add_child(background_entity);
            }

            // 枠線メッシュを作成
            let frame_width = border_config.width + border_config.border_thickness;
            let frame_height = border_config.height + border_config.border_thickness;

            let frame_entity = commands
                .spawn((
                    Mesh2d(meshes.add(Rectangle::new(frame_width, frame_height))),
                    MeshMaterial2d(
                        materials.add(ColorMaterial::from(border_config.unfocused_color)),
                    ),
                    Transform::from_xyz(0.0, 0.0, -2.0), // 背景の後ろに配置
                    BorderFrame(field_entity),
                ))
                .id();

            // 親子関係を設定（オプション）
            commands.entity(field_entity).add_child(frame_entity);
        }
    }

    // 削除された境界線の処理
    for removed_entity in removed_borders.read() {
        // 対応する境界線エンティティを削除
        for (bg_entity, bg_component) in background_entities.iter() {
            if bg_component.0 == removed_entity {
                commands.entity(bg_entity).despawn();
            }
        }

        for (frame_entity, frame_component) in frame_entities.iter() {
            if frame_component.0 == removed_entity {
                commands.entity(frame_entity).despawn();
            }
        }
    }
}

/// 境界線の色を更新するシステム
/// Required Componentsにより、InputImeは自動的に必要なコンポーネントを含む
pub fn border_color_update_system(
    border_fields: Query<
        (Entity, &TextFieldBorder, &InputIme, &InputImeFocus),
        With<TextFieldBorder>,
    >,
    frame_entities: Query<(&MeshMaterial2d<ColorMaterial>, &BorderFrame)>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    for (field_entity, border_config, _input_ime, ime_focus) in border_fields.iter() {
        if !border_config.enabled {
            continue;
        }

        // このテキストフィールドに対応する枠線を探す
        for (material_handle, border_frame) in frame_entities.iter() {
            if border_frame.0 == field_entity {
                if let Some(material) = materials.get_mut(&material_handle.0) {
                    // フォーカス状態に応じて色を変更
                    material.color = if ime_focus.is_focused() {
                        border_config.focused_color
                    } else {
                        border_config.unfocused_color
                    };
                }
            }
        }
    }
}
