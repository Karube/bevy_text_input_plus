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
    Text2d,
    bevy::text::TextBounds::new_horizontal(400.0)
    // Text2dが自動的に追加するコンポーネント（重複を避けるため除去）:
    // - TextFont, TextLayout, Transform, Visibility
    // - TextColor, Anchor, VisibilityClass
)]
pub struct InputIme;

impl InputIme {
    /// 最もシンプルなテキストフィールドを作成
    /// 使用例: `commands.spawn(InputIme::new());`
    pub fn new() -> (Self, TextLayout) {
        (
            Self::default(),
            TextLayout {
                justify: JustifyText::Left,
                ..default()
            },
        )
    }

    /// 初期テキスト付きフィールドを作成
    /// 使用例: `commands.spawn(InputIme::with_text("Hello"));`
    pub fn with_text(text: impl Into<String>) -> (Self, InputImeState, TextLayout) {
        (
            Self::default(),
            InputImeState::with_text(text.into()),
            TextLayout {
                justify: JustifyText::Left,
                ..default()
            },
        )
    }

    /// フォーカス付きフィールドを作成
    /// 使用例: `commands.spawn(InputIme::focused());`
    pub fn focused() -> (Self, InputImeFocus, TextInputFocus, TextLayout) {
        (
            Self::default(),
            InputImeFocus::focused(),
            TextInputFocus,
            TextLayout {
                justify: JustifyText::Left,
                ..default()
            },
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
        )
    }

    /// 複数行フィールドを作成
    /// 使用例: `commands.spawn(InputIme::multiline());`
    pub fn multiline() -> (Self, InputImeSettings, TextLayout) {
        (
            Self::default(),
            InputImeSettings::multiline(),
            TextLayout {
                justify: JustifyText::Left,
                ..default()
            },
        )
    }

    /// パスワードフィールドを作成
    /// 使用例: `commands.spawn(InputIme::password());`
    pub fn password() -> (Self, InputImeSettings, TextLayout) {
        (
            Self::default(),
            InputImeSettings::password(),
            TextLayout {
                justify: JustifyText::Left,
                ..default()
            },
        )
    }

    /// カスタムフォント付きフィールドを作成
    /// 使用例: `commands.spawn(InputIme::with_font(font_handle));`
    pub fn with_font(font: Handle<Font>) -> (Self, TextFont, TextLayout) {
        (
            Self::default(),
            TextFont {
                font,
                font_size: 24.0,
                ..default()
            },
            TextLayout {
                justify: JustifyText::Left,
                ..default()
            },
        )
    }

    /// カスタム色付きフィールドを作成
    /// 使用例: `commands.spawn(InputIme::with_color(Color::BLUE));`
    pub fn with_color(color: Color) -> (Self, TextColor, TextLayout) {
        (
            Self::default(),
            TextColor(color),
            TextLayout {
                justify: JustifyText::Left,
                ..default()
            },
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
            width: 408.0, // TextBounds(400.0) + 8.0 パディング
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

    /// カーソルを上の行に移動
    pub fn move_cursor_up(&mut self, settings: &InputImeSettings) {
        if !settings.multiline {
            return;
        }

        let (current_line, current_col) = self.get_line_col_from_pos(self.cursor_char_pos);
        if current_line == 0 {
            return; // 最上行なので移動しない
        }

        let target_line = current_line - 1;
        let line_length = self.get_line_length(target_line);
        let target_col = current_col.min(line_length);
        let new_pos = self.get_pos_from_line_col(target_line, target_col);
        self.set_cursor_pos(new_pos);
    }

    /// カーソルを下の行に移動
    pub fn move_cursor_down(&mut self, settings: &InputImeSettings) {
        if !settings.multiline {
            return;
        }

        let (current_line, current_col) = self.get_line_col_from_pos(self.cursor_char_pos);
        let line_count = self.get_line_count();
        if current_line >= line_count - 1 {
            return; // 最下行なので移動しない
        }

        let target_line = current_line + 1;
        let line_length = self.get_line_length(target_line);
        let target_col = current_col.min(line_length);
        let new_pos = self.get_pos_from_line_col(target_line, target_col);
        self.set_cursor_pos(new_pos);
    }

    /// 文字位置から行・列を取得
    pub fn get_line_col_from_pos(&self, pos: usize) -> (usize, usize) {
        let mut line = 0;
        let mut col = 0;

        for (i, ch) in self.text.chars().enumerate() {
            if i == pos {
                break;
            }
            if ch == '\n' {
                line += 1;
                col = 0;
            } else {
                col += 1;
            }
        }

        (line, col)
    }

    /// 行・列から文字位置を取得
    pub fn get_pos_from_line_col(&self, target_line: usize, target_col: usize) -> usize {
        let mut line = 0;
        let mut col = 0;
        let mut pos = 0;

        for ch in self.text.chars() {
            if line == target_line && col == target_col {
                break;
            }

            if ch == '\n' {
                if line == target_line {
                    break; // 目標行の行末に到達
                }
                line += 1;
                col = 0;
            } else {
                col += 1;
            }
            pos += 1;
        }

        pos
    }

    /// 行数を取得
    pub fn get_line_count(&self) -> usize {
        if self.text.is_empty() {
            return 1;
        }

        let mut count = 1;
        for ch in self.text.chars() {
            if ch == '\n' {
                count += 1;
            }
        }
        count
    }

    /// 指定行の文字数を取得（改行文字は含まない）
    pub fn get_line_length(&self, line_index: usize) -> usize {
        let mut current_line = 0;
        let mut char_count = 0;

        for ch in self.text.chars() {
            if current_line == line_index {
                if ch == '\n' {
                    return char_count;
                }
                char_count += 1;
            } else if ch == '\n' {
                current_line += 1;
                char_count = 0;
            }
        }

        if current_line == line_index {
            char_count
        } else {
            0
        }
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
            "Anchor should be present (auto-added by Text2d)"
        );
        assert!(
            world.entity(entity).contains::<TextLayout>(),
            "TextLayout should be present"
        );
        assert!(
            world.entity(entity).contains::<bevy::text::TextBounds>(),
            "TextBounds should be present"
        );

        // デフォルト状態の確認
        let state = world.entity(entity).get::<InputImeState>().unwrap();
        assert!(state.text().is_empty(), "Text should be empty by default");
        assert_eq!(state.cursor_pos(), 0, "Cursor should be at start");

        let focus = world.entity(entity).get::<InputImeFocus>().unwrap();
        assert!(!focus.focused, "Focus should be false by default");

        // Anchorは Text2d のデフォルト値（Center）であることを確認
        let anchor = world.entity(entity).get::<bevy::sprite::Anchor>().unwrap();
        assert_eq!(
            *anchor,
            bevy::sprite::Anchor::Center,
            "Anchor should be Center (Text2d default)"
        );

        // TextLayoutが正しく設定されることを確認
        let text_layout = world.entity(entity).get::<TextLayout>().unwrap();
        assert_eq!(
            text_layout.justify,
            JustifyText::Left,
            "TextLayout should be Left"
        );

        // TextBoundsが正しく設定されることを確認
        let text_bounds = world
            .entity(entity)
            .get::<bevy::text::TextBounds>()
            .unwrap();
        assert_eq!(
            text_bounds.width,
            Some(400.0),
            "TextBounds width should be 400.0"
        );
    }

    #[test]
    fn test_enter_key_inserts_newline() {
        let mut state = InputImeState::default();
        let settings = InputImeSettings::multiline();

        state.insert_str("Hello", &settings);
        state.insert_str("\n", &settings);
        state.insert_str("World", &settings);

        assert_eq!(state.text(), "Hello\nWorld");
        assert_eq!(state.cursor_pos(), 11); // "Hello\nWorld" = 11 chars
    }

    #[test]
    fn test_cursor_up_down_movement() {
        let mut state = InputImeState::with_text("Line 1\nLine 2\nLine 3");
        let settings = InputImeSettings::multiline();

        // カーソルを2行目の"Line 2"の最後に移動
        state.set_cursor_pos(13); // "Line 1\nLine 2" = 13 chars

        // 上に移動
        state.move_cursor_up(&settings);
        assert_eq!(state.cursor_pos(), 6); // "Line 1"の最後

        // 下に移動
        state.move_cursor_down(&settings);
        assert_eq!(state.cursor_pos(), 13); // "Line 2"の最後に戻る

        // さらに下に移動
        state.move_cursor_down(&settings);
        assert_eq!(state.cursor_pos(), 20); // "Line 3"の最後
    }

    #[test]
    fn test_delete_key() {
        let mut state = InputImeState::with_text("Hello\nWorld");
        let settings = InputImeSettings::multiline();

        // "Hello"の最後にカーソルを置く
        state.set_cursor_pos(5);

        // Delete押下で改行を削除
        state.delete_char_after_cursor(&settings);
        assert_eq!(state.text(), "HelloWorld");
        assert_eq!(state.cursor_pos(), 5);
    }

    #[test]
    fn test_line_navigation() {
        let mut state = InputImeState::with_text("Short\nA very long line\nEnd");
        let settings = InputImeSettings::multiline();

        // 2行目の途中にカーソルを置く
        state.set_cursor_pos(15); // "Short\nA very lo"の位置

        // 上の行に移動（短い行）
        state.move_cursor_up(&settings);
        assert_eq!(state.cursor_pos(), 5); // "Short"の最後（行が短いので）

        // 下の行に戻る
        state.move_cursor_down(&settings);
        assert_eq!(state.cursor_pos(), 11); // 元の列位置を保持しようとするが、行の長さまで
    }

    #[test]
    fn test_home_end_multiline() {
        let mut state = InputImeState::with_text("Line 1\nLine 2\nLine 3");
        let settings = InputImeSettings::multiline();

        // 2行目の途中にカーソルを置く
        state.set_cursor_pos(10); // "Line 1\nLin"の位置

        // Home（行頭へ）
        state.move_cursor_to_line_start(&settings);
        assert_eq!(state.cursor_pos(), 7); // "Line 1\n"の後

        // End（行末へ）
        state.move_cursor_to_line_end(&settings);
        assert_eq!(state.cursor_pos(), 13); // "Line 1\nLine 2"の位置
    }

    #[test]
    fn test_line_count_and_length() {
        let state = InputImeState::with_text("Hello\nWorld\n");

        assert_eq!(state.get_line_count(), 3); // 3行（最後の空行含む）
        assert_eq!(state.get_line_length(0), 5); // "Hello"
        assert_eq!(state.get_line_length(1), 5); // "World"
        assert_eq!(state.get_line_length(2), 0); // 空行
    }

    #[test]
    fn test_line_col_conversion() {
        let state = InputImeState::with_text("ABC\nDEFG\nHI");

        // 文字位置から行・列を取得
        assert_eq!(state.get_line_col_from_pos(0), (0, 0)); // 'A'
        assert_eq!(state.get_line_col_from_pos(3), (0, 3)); // '\n'の位置
        assert_eq!(state.get_line_col_from_pos(4), (1, 0)); // 'D'
        assert_eq!(state.get_line_col_from_pos(9), (2, 0)); // 'H'

        // 行・列から文字位置を取得
        assert_eq!(state.get_pos_from_line_col(0, 2), 2); // 'C'
        assert_eq!(state.get_pos_from_line_col(1, 3), 7); // 'G'
        assert_eq!(state.get_pos_from_line_col(2, 1), 10); // 'I'
    }

    #[test]
    fn test_cursor_position_after_newline() {
        use crate::font_metrics::{CosmicFontMetrics, FontMetrics, TextLayoutInfo};

        let metrics = CosmicFontMetrics::new();
        let settings = InputImeSettings::multiline();

        // テスト1: 空文字からEnterを押した場合
        let mut state = InputImeState::default();
        state.insert_str("\n", &settings);
        assert_eq!(state.text(), "\n");
        assert_eq!(state.cursor_pos(), 1);

        let layout = TextLayoutInfo::calculate(state.text(), 24.0, &metrics);
        assert_eq!(layout.line_starts, vec![0, 1]);
        assert_eq!(layout.line_count, 2);

        let line_index = layout.char_pos_to_line(state.cursor_pos());
        let line_offset = layout.char_pos_to_line_offset(state.cursor_pos());
        assert_eq!(line_index, 1);
        assert_eq!(line_offset, 0);

        // テスト2: "Hello" + Enter
        let mut state2 = InputImeState::default();
        state2.insert_str("Hello", &settings);
        state2.insert_str("\n", &settings);
        assert_eq!(state2.text(), "Hello\n");
        assert_eq!(state2.cursor_pos(), 6);

        let layout2 = TextLayoutInfo::calculate(state2.text(), 24.0, &metrics);
        assert_eq!(layout2.line_starts, vec![0, 6]);
        assert_eq!(layout2.line_count, 2);

        let line_index2 = layout2.char_pos_to_line(state2.cursor_pos());
        let line_offset2 = layout2.char_pos_to_line_offset(state2.cursor_pos());
        assert_eq!(line_index2, 1);
        assert_eq!(line_offset2, 0);
    }

    #[test]
    fn test_up_arrow_key_detailed() {
        let settings = InputImeSettings::multiline();

        // テスト1: 3行のテキストで上矢印キーのテスト
        let mut state = InputImeState::with_text("Line1\nLine2\nLine3");

        // 最後の行（Line3の最後）にカーソルを置く
        state.set_cursor_pos(17); // "Line1\nLine2\nLine3" = 17文字
        assert_eq!(state.get_line_col_from_pos(state.cursor_pos()), (2, 5));

        // 上矢印を押す：Line2の最後へ
        state.move_cursor_up(&settings);
        assert_eq!(state.cursor_pos(), 11); // "Line1\nLine2" = 11文字
        assert_eq!(state.get_line_col_from_pos(state.cursor_pos()), (1, 5));

        // もう一度上矢印を押す：Line1の最後へ
        state.move_cursor_up(&settings);
        assert_eq!(state.cursor_pos(), 5); // "Line1" = 5文字
        assert_eq!(state.get_line_col_from_pos(state.cursor_pos()), (0, 5));

        // さらに上矢印を押す：最上行なので移動しない
        state.move_cursor_up(&settings);
        assert_eq!(state.cursor_pos(), 5); // 変化なし
        assert_eq!(state.get_line_col_from_pos(state.cursor_pos()), (0, 5));
    }

    #[test]
    fn test_up_arrow_key_short_to_long_line() {
        let settings = InputImeSettings::multiline();

        // 長い行→短い行→長い行のパターン
        let mut state =
            InputImeState::with_text("Very long first line\nShort\nAnother very long line");

        // 最後の行の途中にカーソルを置く
        state.set_cursor_pos(35); // "Very long first line\nShort\nAnother v" = 35文字
        assert_eq!(state.get_line_col_from_pos(state.cursor_pos()), (2, 8));

        // 上矢印：短い行の最後へ（行が短いので）
        state.move_cursor_up(&settings);
        assert_eq!(state.cursor_pos(), 26); // "Very long first line\nShort" = 26文字
        assert_eq!(state.get_line_col_from_pos(state.cursor_pos()), (1, 5));

        // さらに上矢印：長い行の同じ列位置へ（列5：短い行の最後の列位置が使用される）
        state.move_cursor_up(&settings);
        assert_eq!(state.cursor_pos(), 5); // "Very " = 5文字
        assert_eq!(state.get_line_col_from_pos(state.cursor_pos()), (0, 5));
    }

    #[test]
    fn test_up_arrow_key_empty_lines() {
        let settings = InputImeSettings::multiline();

        // 空行を含むテキスト
        let mut state = InputImeState::with_text("Line1\n\nLine3");

        // 3行目（Line3）の最後にカーソルを置く
        state.set_cursor_pos(12); // "Line1\n\nLine3" = 12文字
        assert_eq!(state.get_line_col_from_pos(state.cursor_pos()), (2, 5));

        // 上矢印：空行（2行目）へ
        state.move_cursor_up(&settings);
        assert_eq!(state.cursor_pos(), 6); // "Line1\n" = 6文字（空行の開始）
        assert_eq!(state.get_line_col_from_pos(state.cursor_pos()), (1, 0));

        // さらに上矢印：1行目の先頭へ（空行の列位置0が使用される）
        state.move_cursor_up(&settings);
        assert_eq!(state.cursor_pos(), 0); // "Line1"の先頭
        assert_eq!(state.get_line_col_from_pos(state.cursor_pos()), (0, 0));
    }

    #[test]
    fn test_up_arrow_key_single_line_mode() {
        let settings = InputImeSettings::single_line();

        let mut state = InputImeState::with_text("Line1\nLine2");
        state.set_cursor_pos(11); // "Line1\nLine2" = 11文字

        // 単一行モードでは上矢印は無効
        state.move_cursor_up(&settings);
        assert_eq!(state.cursor_pos(), 11); // 変化なし
    }
}
