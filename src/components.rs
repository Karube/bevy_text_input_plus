use bevy::prelude::*;
use bevy::text::JustifyText;

/// IMEプリエディットの状態
#[derive(Debug, Clone, Default)]
pub struct ImePreEditState {
    /// プリエディット中のテキスト
    pub text: String,
    /// プリエディット内のカーソルの位置範囲
    pub cursor: Option<(usize, usize)>,
}

/// IME対応のテキスト入力コンポーネント（新しいシンプル版）
/// すべての機能は他のコンポーネントに分散されています
#[derive(Component, Default, Debug)]
#[require(
    InputImeSettings,
    InputImeState,
    InputImeFocus,
    TextFieldBorder,
    Text2d
    // Text2dが自動的に追加するコンポーネント（重複を避けるため除去）:
    // - TextFont, TextLayout, TextBounds, Transform, Visibility
    // - TextColor, Anchor, VisibilityClass
)]
pub struct InputIme;

impl InputIme {
    /// 最もシンプルなテキストフィールドを作成
    /// 使用例: `commands.spawn(InputIme::new());`
    pub fn new() -> (Self, TextLayout, bevy::sprite::Anchor) {
        (
            Self::default(),
            TextLayout {
                justify: JustifyText::Left,
                ..default()
            },
            bevy::sprite::Anchor::TopLeft,
        )
    }

    /// 初期テキスト付きフィールドを作成
    /// 使用例: `commands.spawn(InputIme::with_text("Hello"));`
    pub fn with_text(
        text: impl Into<String>,
    ) -> (Self, InputImeState, TextLayout, bevy::sprite::Anchor) {
        (
            Self::default(),
            InputImeState::with_text(text.into()),
            TextLayout {
                justify: JustifyText::Left,
                ..default()
            },
            bevy::sprite::Anchor::TopLeft,
        )
    }

    /// フォーカス付きフィールドを作成
    /// 使用例: `commands.spawn(InputIme::focused());`
    pub fn focused() -> (
        Self,
        InputImeFocus,
        TextInputFocus,
        TextLayout,
        bevy::sprite::Anchor,
    ) {
        (
            Self::default(),
            InputImeFocus::focused(),
            TextInputFocus,
            TextLayout {
                justify: JustifyText::Left,
                ..default()
            },
            bevy::sprite::Anchor::TopLeft,
        )
    }

    /// フォーカス付き + テキスト付きフィールドを作成
    /// 使用例: `commands.spawn(InputIme::focused_with_text("Hello"));`
    pub fn focused_with_text(
        text: impl Into<String>,
    ) -> (
        Self,
        InputImeState,
        InputImeFocus,
        TextInputFocus,
        TextLayout,
        bevy::sprite::Anchor,
    ) {
        (
            Self::default(),
            InputImeState::with_text(text.into()),
            InputImeFocus::focused(),
            TextInputFocus,
            TextLayout {
                justify: JustifyText::Left,
                ..default()
            },
            bevy::sprite::Anchor::TopLeft,
        )
    }

    /// 複数行フィールドを作成
    /// 使用例: `commands.spawn(InputIme::multiline());`
    pub fn multiline() -> (Self, InputImeSettings, bevy::sprite::Anchor) {
        (
            Self::default(),
            InputImeSettings::multiline(),
            bevy::sprite::Anchor::TopLeft,
        )
    }

    /// パスワードフィールドを作成
    /// 使用例: `commands.spawn(InputIme::password());`
    pub fn password() -> (Self, InputImeSettings, bevy::sprite::Anchor) {
        (
            Self::default(),
            InputImeSettings::password(),
            bevy::sprite::Anchor::TopLeft,
        )
    }

    /// カスタムフォント付きフィールドを作成
    /// 使用例: `commands.spawn(InputIme::with_font(font_handle));`
    pub fn with_font(font: Handle<Font>) -> (Self, TextFont, bevy::sprite::Anchor) {
        (
            Self::default(),
            TextFont {
                font,
                font_size: 24.0,
                ..default()
            },
            bevy::sprite::Anchor::TopLeft,
        )
    }

    /// カスタム色付きフィールドを作成
    /// 使用例: `commands.spawn(InputIme::with_color(Color::BLUE));`
    pub fn with_color(color: Color) -> (Self, TextColor, bevy::sprite::Anchor) {
        (
            Self::default(),
            TextColor(color),
            bevy::sprite::Anchor::TopLeft,
        )
    }
}

/// テキスト入力フィールドがフォーカスを持っていることを示すマーカーコンポーネント
#[derive(Component)]
pub struct TextInputFocus;

/// カーソルとテキストフィールドの関連付けコンポーネント
#[derive(Component)]
pub struct CursorForField(pub Entity);

/// カーソルの点滅状態を管理するコンポーネント
#[derive(Component)]
pub struct CursorBlink {
    /// 点滅タイマー
    pub timer: Timer,
    /// 現在の表示状態
    pub visible: bool,
}

/// プリエディットテキストのアンダーライン用コンポーネント
#[derive(Component)]
pub struct PreeditUnderline;

/// テキストフィールドの境界線設定
#[derive(Component, Debug, Clone)]
pub struct TextFieldBorder {
    /// 境界線を表示するかどうか
    pub enabled: bool,
    /// 境界線の幅
    pub width: f32,
    /// 境界線の高さ
    pub height: f32,
    /// フォーカス時の色
    pub focused_color: Color,
    /// 非フォーカス時の色
    pub unfocused_color: Color,
    /// 背景色（None = 透明）
    pub background_color: Option<Color>,
    /// 境界線の太さ
    pub border_thickness: f32,
}

impl Default for TextFieldBorder {
    fn default() -> Self {
        Self {
            enabled: true,
            width: 404.0,
            height: 54.0,
            focused_color: Color::srgba(0.3, 0.7, 1.0, 0.8), // 青色
            unfocused_color: Color::srgba(1.0, 1.0, 1.0, 0.5), // 白色
            background_color: Some(Color::srgba(0.2, 0.2, 0.2, 0.8)), // 灰色背景
            border_thickness: 2.0,
        }
    }
}

impl TextFieldBorder {
    /// 境界線を無効にする
    pub fn disabled() -> Self {
        Self {
            enabled: false,
            ..default()
        }
    }

    /// カスタム色で境界線を作成
    pub fn with_colors(mut self, focused: Color, unfocused: Color) -> Self {
        self.focused_color = focused;
        self.unfocused_color = unfocused;
        self
    }

    /// カスタムサイズで境界線を作成
    pub fn with_size(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    /// 背景色を設定
    pub fn with_background(mut self, color: Option<Color>) -> Self {
        self.background_color = color;
        self
    }

    /// 境界線の太さを設定
    pub fn with_border_thickness(mut self, thickness: f32) -> Self {
        self.border_thickness = thickness;
        self
    }
}

/// 境界線の背景メッシュを示すマーカーコンポーネント
#[derive(Component)]
pub struct BorderBackground(pub Entity);

/// 境界線の枠メッシュを示すマーカーコンポーネント
#[derive(Component)]
pub struct BorderFrame(pub Entity);

/// カーソルのカスタム色設定コンポーネント
/// Noneの場合はテキスト色を使用
#[derive(Component, Clone, Copy)]
pub struct CursorColor(pub Option<Color>);

// === 新しいRequired Components用カスタムコンポーネント ===

/// 入力設定コンポーネント
#[derive(Component, Clone, Debug)]
pub struct InputImeSettings {
    /// 複数行モード
    pub multiline: bool,
    /// 読み取り専用
    pub readonly: bool,
    /// 最大文字数制限（None = 無制限）
    pub max_chars: Option<usize>,
    /// パスワードマスク文字
    pub mask_character: Option<char>,
}

impl Default for InputImeSettings {
    fn default() -> Self {
        Self {
            multiline: false,
            readonly: false,
            max_chars: None,
            mask_character: None,
        }
    }
}

impl InputImeSettings {
    /// 複数行モードを設定
    pub fn multiline() -> Self {
        Self {
            multiline: true,
            ..Default::default()
        }
    }

    /// 単一行モードを設定
    pub fn single_line() -> Self {
        Self {
            multiline: false,
            ..Default::default()
        }
    }

    /// 最大文字数を設定
    pub fn with_max_chars(mut self, max: usize) -> Self {
        self.max_chars = Some(max);
        self
    }

    /// 読み取り専用を設定
    pub fn readonly(mut self) -> Self {
        self.readonly = true;
        self
    }

    /// パスワードマスクを設定（デフォルト: '*'）
    pub fn password() -> Self {
        Self {
            mask_character: Some('*'),
            ..Default::default()
        }
    }

    /// カスタムマスク文字でパスワードマスクを設定
    pub fn password_with_mask(mut self, mask_char: char) -> Self {
        self.mask_character = Some(mask_char);
        self
    }
}

/// 内部状態コンポーネント
#[derive(Component, Clone, Debug)]
pub struct InputImeState {
    /// 現在のテキスト内容
    pub text: String,
    /// カーソルのバイト位置
    pub cursor_byte_pos: usize,
    /// カーソルの文字位置
    pub cursor_char_pos: usize,
    /// IMEプリエディットの状態
    pub preedit_state: Option<ImePreEditState>,
}

impl Default for InputImeState {
    fn default() -> Self {
        Self {
            text: String::new(),
            cursor_byte_pos: 0,
            cursor_char_pos: 0,
            preedit_state: None,
        }
    }
}

impl InputImeState {
    /// テキスト付きで作成
    pub fn with_text(text: impl Into<String>) -> Self {
        let text = text.into();
        let cursor_byte_pos = text.len();
        let cursor_char_pos = text.chars().count();
        Self {
            text,
            cursor_byte_pos,
            cursor_char_pos,
            preedit_state: None,
        }
    }

    /// テキストを取得
    pub fn text(&self) -> &str {
        &self.text
    }

    /// カーソルの文字位置を取得
    pub fn cursor_pos(&self) -> usize {
        self.cursor_char_pos
    }

    /// IMEプリエディット状態を取得
    pub fn preedit_state(&self) -> Option<&ImePreEditState> {
        self.preedit_state.as_ref()
    }

    /// テキストを設定
    pub fn set_text(&mut self, text: impl Into<String>) {
        let text = text.into();
        self.text = text;
        self.cursor_byte_pos = self.text.len();
        self.cursor_char_pos = self.text.chars().count();
    }

    /// カーソルの文字位置を設定
    pub fn set_cursor_pos(&mut self, pos: usize) {
        let char_count = self.text.chars().count();
        self.cursor_char_pos = pos.min(char_count);

        // 文字位置からバイト位置に変換
        self.cursor_byte_pos = self
            .text
            .char_indices()
            .nth(self.cursor_char_pos)
            .map(|(idx, _)| idx)
            .unwrap_or(self.text.len());
    }

    /// IMEプリエディット状態を設定
    pub fn set_preedit_state(&mut self, state: Option<ImePreEditState>) {
        self.preedit_state = state;
    }

    /// 文字を挿入
    pub fn insert_str(&mut self, s: &str, settings: &InputImeSettings) {
        if settings.readonly {
            return;
        }

        // 最大文字数チェック
        if let Some(max) = settings.max_chars {
            let current_chars = self.text.chars().count();
            let insert_chars = s.chars().count();
            if current_chars + insert_chars > max {
                return;
            }
        }

        self.text.insert_str(self.cursor_byte_pos, s);
        let inserted_bytes = s.len();
        let inserted_chars = s.chars().count();
        self.cursor_byte_pos += inserted_bytes;
        self.cursor_char_pos += inserted_chars;
    }

    /// カーソルの前の文字を削除（バックスペース）
    pub fn delete_char_before_cursor(&mut self, settings: &InputImeSettings) {
        if settings.readonly || self.cursor_byte_pos == 0 {
            return;
        }

        // カーソルの前の文字を見つける
        let mut char_indices: Vec<_> = self.text.char_indices().collect();
        char_indices.push((self.text.len(), '\0')); // 終端マーカー

        for i in 1..char_indices.len() {
            if char_indices[i].0 == self.cursor_byte_pos {
                let start = char_indices[i - 1].0;
                self.text.drain(start..self.cursor_byte_pos);
                self.cursor_byte_pos = start;
                self.cursor_char_pos = self.cursor_char_pos.saturating_sub(1);
                break;
            }
        }
    }

    /// カーソルの後の文字を削除（Delete）
    pub fn delete_char_after_cursor(&mut self, settings: &InputImeSettings) {
        if settings.readonly || self.cursor_byte_pos >= self.text.len() {
            return;
        }

        // カーソルの後の文字を見つける
        let char_indices: Vec<_> = self.text.char_indices().collect();

        for i in 0..char_indices.len() {
            if char_indices[i].0 >= self.cursor_byte_pos {
                let start = char_indices[i].0;
                let end = if i + 1 < char_indices.len() {
                    char_indices[i + 1].0
                } else {
                    self.text.len()
                };
                self.text.drain(start..end);
                break;
            }
        }
    }

    /// カーソルを左に移動
    pub fn move_cursor_left(&mut self) {
        if self.cursor_char_pos > 0 {
            self.set_cursor_pos(self.cursor_char_pos - 1);
        }
    }

    /// カーソルを右に移動
    pub fn move_cursor_right(&mut self) {
        let char_count = self.text.chars().count();
        if self.cursor_char_pos < char_count {
            self.set_cursor_pos(self.cursor_char_pos + 1);
        }
    }

    /// カーソルを行の先頭に移動
    pub fn move_cursor_to_line_start(&mut self, settings: &InputImeSettings) {
        if !settings.multiline {
            self.set_cursor_pos(0);
            return;
        }

        // 現在の行の開始位置を見つける
        let mut line_start = 0;
        for (i, ch) in self.text.chars().enumerate() {
            if i >= self.cursor_char_pos {
                break;
            }
            if ch == '\n' {
                line_start = i + 1;
            }
        }
        self.set_cursor_pos(line_start);
    }

    /// カーソルを行の末尾に移動
    pub fn move_cursor_to_line_end(&mut self, settings: &InputImeSettings) {
        if !settings.multiline {
            self.set_cursor_pos(self.text.chars().count());
            return;
        }

        // 現在の行の終了位置を見つける
        let mut char_pos = 0;
        for ch in self.text.chars() {
            if char_pos >= self.cursor_char_pos && ch == '\n' {
                break;
            }
            char_pos += 1;
        }
        self.set_cursor_pos(char_pos);
    }
}

/// フォーカス状態コンポーネント
#[derive(Component, Clone, Debug)]
pub struct InputImeFocus {
    /// フォーカス状態
    pub focused: bool,
}

impl Default for InputImeFocus {
    fn default() -> Self {
        Self { focused: false }
    }
}

impl InputImeFocus {
    /// フォーカス状態で作成
    pub fn focused() -> Self {
        Self { focused: true }
    }

    /// 非フォーカス状態で作成
    pub fn unfocused() -> Self {
        Self { focused: false }
    }

    /// フォーカス状態を取得
    pub fn is_focused(&self) -> bool {
        self.focused
    }

    /// フォーカス状態を設定
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::world::World;

    #[test]
    fn test_required_components_auto_added() {
        let mut world = World::new();
        let entity = world.spawn(InputIme::default()).id();

        // Required Componentsが自動的に追加されることを確認
        assert!(
            world.entity(entity).contains::<InputImeSettings>(),
            "InputImeSettings should be auto-added"
        );
        assert!(
            world.entity(entity).contains::<InputImeState>(),
            "InputImeState should be auto-added"
        );
        assert!(
            world.entity(entity).contains::<InputImeFocus>(),
            "InputImeFocus should be auto-added"
        );
        assert!(
            world.entity(entity).contains::<TextFieldBorder>(),
            "TextFieldBorder should be auto-added"
        );
        assert!(
            world.entity(entity).contains::<Text2d>(),
            "Text2d should be auto-added"
        );
        assert!(
            world.entity(entity).contains::<TextFont>(),
            "TextFont should be auto-added"
        );
        assert!(
            world.entity(entity).contains::<TextLayout>(),
            "TextLayout should be auto-added"
        );
        assert!(
            world.entity(entity).contains::<Transform>(),
            "Transform should be auto-added"
        );
        assert!(
            world.entity(entity).contains::<Visibility>(),
            "Visibility should be auto-added"
        );

        // Text2dが自動的に追加するコンポーネントも確認
        assert!(
            world.entity(entity).contains::<bevy::text::TextBounds>(),
            "TextBounds should be auto-added by Text2d"
        );
        assert!(
            world.entity(entity).contains::<bevy::text::TextColor>(),
            "TextColor should be auto-added by Text2d"
        );
        assert!(
            world.entity(entity).contains::<bevy::sprite::Anchor>(),
            "Anchor should be auto-added by Text2d"
        );

        // TextFont、TextLayoutが正しく追加されることを確認
        let text_font = world.entity(entity).get::<TextFont>().unwrap();
        // Bevyのデフォルトフォントサイズは20.0（Bevy 0.16のデフォルト）
        assert_eq!(
            text_font.font_size, 20.0,
            "Default font size should be 20.0"
        );

        let text_layout = world.entity(entity).get::<TextLayout>().unwrap();
        // Bevyのデフォルトテキスト配置は左揃えであることを確認
        assert_eq!(
            text_layout.justify,
            JustifyText::Left,
            "Default text layout should be Left"
        );
    }

    #[test]
    fn test_focused_method_adds_focus_components() {
        let mut world = World::new();
        let entity = world.spawn(InputIme::focused()).id();

        // InputIme::focused()でフォーカス関連コンポーネントが追加されることを確認
        assert!(
            world.entity(entity).contains::<InputIme>(),
            "InputIme should be present"
        );
        assert!(
            world.entity(entity).contains::<InputImeFocus>(),
            "InputImeFocus should be present"
        );
        assert!(
            world.entity(entity).contains::<TextInputFocus>(),
            "TextInputFocus should be present"
        );

        // フォーカス状態の確認
        let focus = world.entity(entity).get::<InputImeFocus>().unwrap();
        assert!(focus.focused, "Focus should be true");
    }

    #[test]
    fn test_with_text_method() {
        let mut world = World::new();
        let entity = world.spawn(InputIme::with_text("Hello World")).id();

        // InputIme::with_text()でテキスト状態が設定されることを確認
        assert!(
            world.entity(entity).contains::<InputIme>(),
            "InputIme should be present"
        );
        assert!(
            world.entity(entity).contains::<InputImeState>(),
            "InputImeState should be present"
        );

        // テキスト内容の確認
        let state = world.entity(entity).get::<InputImeState>().unwrap();
        assert_eq!(state.text(), "Hello World", "Text should be set correctly");
        assert_eq!(state.cursor_pos(), 11, "Cursor should be at the end");
    }

    #[test]
    fn test_with_font_method() {
        let mut world = World::new();
        let font_handle = Handle::<Font>::default();
        let entity = world.spawn(InputIme::with_font(font_handle.clone())).id();

        // InputIme::with_font()でフォントが設定されることを確認
        assert!(
            world.entity(entity).contains::<InputIme>(),
            "InputIme should be present"
        );
        assert!(
            world.entity(entity).contains::<TextFont>(),
            "TextFont should be present"
        );

        // フォントの内容確認
        let text_font = world.entity(entity).get::<TextFont>().unwrap();
        assert_eq!(
            text_font.font, font_handle,
            "Font handle should be set correctly"
        );
        assert_eq!(text_font.font_size, 24.0, "Font size should be 24.0");
    }

    #[test]
    fn test_with_color_method() {
        let mut world = World::new();
        let test_color = Color::srgb(1.0, 0.0, 0.0); // Red
        let entity = world.spawn(InputIme::with_color(test_color)).id();

        // InputIme::with_color()で色が設定されることを確認
        assert!(
            world.entity(entity).contains::<InputIme>(),
            "InputIme should be present"
        );
        assert!(
            world.entity(entity).contains::<TextColor>(),
            "TextColor should be present"
        );

        // 色の内容確認
        let text_color = world.entity(entity).get::<TextColor>().unwrap();
        assert_eq!(
            text_color.0, test_color,
            "Text color should be set correctly"
        );
    }

    #[test]
    fn test_new_method_simplicity() {
        let mut world = World::new();
        let entity = world.spawn(InputIme::new()).id();

        // InputIme::new()で基本的なコンポーネントが設定されることを確認
        assert!(
            world.entity(entity).contains::<InputIme>(),
            "InputIme should be present"
        );
        assert!(
            world.entity(entity).contains::<InputImeState>(),
            "InputImeState should be present"
        );
        assert!(
            world.entity(entity).contains::<bevy::sprite::Anchor>(),
            "Anchor should be present"
        );

        // デフォルト状態の確認
        let state = world.entity(entity).get::<InputImeState>().unwrap();
        assert!(state.text().is_empty(), "Text should be empty by default");
        assert_eq!(state.cursor_pos(), 0, "Cursor should be at start");

        let focus = world.entity(entity).get::<InputImeFocus>().unwrap();
        assert!(!focus.focused, "Focus should be false by default");

        // Anchorが正しく設定されることを確認
        let anchor = world.entity(entity).get::<bevy::sprite::Anchor>().unwrap();
        assert_eq!(
            *anchor,
            bevy::sprite::Anchor::TopLeft,
            "Anchor should be TopLeft"
        );
    }
}
