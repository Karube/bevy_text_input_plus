use bevy::prelude::*;
use crate::components::{InputIme, CursorBlink, TextFieldBorder};
use crate::undo_redo::History;

/// IME対応テキスト入力フィールドのバンドル
/// 
/// このバンドルはText2dを使用してテキスト入力フィールドを作成するために必要な
/// すべてのコンポーネントを含んでいます
#[derive(Bundle)]
pub struct InputImeBundle {
    /// テキスト入力コンポーネント
    pub input_ime: InputIme,
    
    /// テキスト表示コンポーネント
    pub text_2d: Text2d,
    
    /// テキストフォント設定
    pub text_font: TextFont,
    
    /// テキストレイアウト設定
    pub text_layout: TextLayout,
    
    /// テキスト色設定
    pub text_color: TextColor,
    
    /// Transformコンポーネント（位置・回転・スケール）
    pub transform: Transform,
    
    /// GlobalTransform（継承された Transform）
    pub global_transform: GlobalTransform,
    
    /// 可視性設定
    pub visibility: Visibility,
    
    /// 継承可視性
    pub inherited_visibility: InheritedVisibility,
    
    /// ビュー可視性
    pub view_visibility: ViewVisibility,
    
    /// Undo/Redoヒストリー
    pub history: History,
    
    // /// カーソル点滅設定
    // pub cursor_blink: CursorBlink,
}

impl Default for InputImeBundle {
    fn default() -> Self {
        Self {
            input_ime: InputIme::default(),
            text_2d: Text2d::new(""),
            text_font: TextFont {
                font_size: 24.0,
                ..default()
            },
            text_layout: TextLayout::default(),
            text_color: TextColor(Color::WHITE),
            transform: Transform::default(),
            global_transform: GlobalTransform::default(),
            visibility: Visibility::default(),
            inherited_visibility: InheritedVisibility::default(),
            view_visibility: ViewVisibility::default(),
            history: History::default(),
            // cursor_blink: CursorBlink {
            //     timer: Timer::from_seconds(0.5, TimerMode::Repeating),
            //     visible: true,
            // },
        }
    }
}

impl InputImeBundle {
    /// 新しいInputImeBundleを作成
    pub fn new(text: impl Into<String>) -> Self {
        let mut bundle = Self::default();
        bundle.input_ime.set_text(text);
        bundle.text_2d = Text2d::new(bundle.input_ime.text());
        bundle
    }
    
    /// 単一行のテキスト入力フィールドを作成
    pub fn single_line(text: impl Into<String>) -> Self {
        let mut bundle = Self::new(text);
        bundle.input_ime = InputIme::new();
        bundle
    }
    
    /// 複数行のテキスト入力フィールドを作成
    pub fn multiline(text: impl Into<String>) -> Self {
        let mut bundle = Self::new(text);
        bundle.input_ime = InputIme::multiline();
        bundle
    }
    
    /// フォントサイズを設定
    pub fn with_font_size(mut self, size: f32) -> Self {
        self.text_font.font_size = size;
        self
    }
    
    /// フォントを設定
    pub fn with_font(mut self, font: Handle<Font>) -> Self {
        self.text_font.font = font;
        self
    }
    
    /// テキスト色を設定
    pub fn with_color(mut self, color: Color) -> Self {
        self.text_color = TextColor(color);
        self
    }
    
    /// 位置を設定
    pub fn with_position(mut self, position: Vec3) -> Self {
        self.transform.translation = position;
        self
    }
    
    /// 最大文字数を設定
    pub fn with_max_chars(mut self, max: usize) -> Self {
        self.input_ime = self.input_ime.with_max_chars(max);
        self
    }
    
    /// 読み取り専用モードを設定
    pub fn with_readonly(mut self, readonly: bool) -> Self {
        self.input_ime = self.input_ime.with_readonly(readonly);
        self
    }
    
    /// テキストの配置を設定
    pub fn with_text_alignment(mut self, alignment: JustifyText) -> Self {
        self.text_layout.justify = alignment;
        self
    }
    
    /// 境界線を設定
    pub fn with_border(self, border: TextFieldBorder) -> (Self, TextFieldBorder) {
        (self, border)
    }
    
    /// デフォルトの境界線を追加
    pub fn with_default_border(self) -> (Self, TextFieldBorder) {
        (self, TextFieldBorder::default())
    }
    
    /// 境界線を無効にして追加
    pub fn with_no_border(self) -> (Self, TextFieldBorder) {
        (self, TextFieldBorder::disabled())
    }
}

/// カーソル表示用のバンドル
#[derive(Bundle)]
pub struct CursorBundle {
    /// Spriteコンポーネント（カーソルの見た目）
    pub sprite: Sprite,
    
    /// Transformコンポーネント（位置・回転・スケール）
    pub transform: Transform,
    
    /// GlobalTransform（継承された Transform）
    pub global_transform: GlobalTransform,
    
    /// 可視性設定
    pub visibility: Visibility,
    
    /// 継承可視性
    pub inherited_visibility: InheritedVisibility,
    
    /// ビュー可視性
    pub view_visibility: ViewVisibility,
}

impl Default for CursorBundle {
    fn default() -> Self {
        Self {
            sprite: Sprite {
                color: Color::WHITE,
                custom_size: Some(Vec2::new(2.0, 20.0)),
                ..default()
            },
            transform: Transform::default(),
            global_transform: GlobalTransform::default(),
            visibility: Visibility::default(),
            inherited_visibility: InheritedVisibility::default(),
            view_visibility: ViewVisibility::default(),
        }
    }
}

impl CursorBundle {
    /// 新しいCursorBundleを作成
    pub fn new() -> Self {
        Self::default()
    }
    
    /// カーソルの色を設定
    pub fn with_color(mut self, color: Color) -> Self {
        self.sprite.color = color;
        self
    }
    
    /// カーソルのサイズを設定
    pub fn with_size(mut self, size: Vec2) -> Self {
        self.sprite.custom_size = Some(size);
        self
    }
    
    /// カーソルの位置を設定
    pub fn with_position(mut self, position: Vec3) -> Self {
        self.transform.translation = position;
        self
    }
}