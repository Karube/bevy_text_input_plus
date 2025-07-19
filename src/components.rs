use bevy::prelude::*;

/// IMEプリエディットの状態
#[derive(Debug, Clone, Default)]
pub struct ImePreEditState {
    /// プリエディット中のテキスト
    pub text: String,
    /// プリエディット内のカーソルの位置範囲
    pub cursor: Option<(usize, usize)>,
}

/// IME対応のテキスト入力コンポーネント
#[derive(Component, Debug, Clone)]
pub struct InputIme {
    /// 現在のテキスト内容
    text: String,
    /// カーソルのバイト位置
    cursor_byte_pos: usize,
    /// カーソルの文字位置
    cursor_char_pos: usize,
    /// IMEプリエディットの状態
    preedit_state: Option<ImePreEditState>,
    /// フォーカス状態
    has_focus: bool,
    /// 最大文字数制限（None = 無制限）
    max_chars: Option<usize>,
    /// 複数行モード状態
    multiline: bool,
    /// 読み取り専用
    readonly: bool,
}

impl Default for InputIme {
    fn default() -> Self {
        Self {
            text: String::new(),
            cursor_byte_pos: 0,
            cursor_char_pos: 0,
            preedit_state: None,
            has_focus: false,
            max_chars: None,
            multiline: false,
            readonly: false,
        }
    }
}

impl InputIme {
    /// 新しいInputImeを作成
    pub fn new() -> Self {
        Self::default()
    }

    /// 複数行モード用の構築子
    pub fn multiline() -> Self {
        Self {
            multiline: true,
            ..default()
        }
    }

    /// テキストを取得
    pub fn text(&self) -> &str {
        &self.text
    }

    /// テキストを設定
    pub fn set_text(&mut self, text: impl Into<String>) {
        let text = text.into();
        self.text = text;
        self.cursor_byte_pos = self.text.len();
        self.cursor_char_pos = self.text.chars().count();
    }

    /// カーソルの文字位置を取得
    pub fn cursor_pos(&self) -> usize {
        self.cursor_char_pos
    }

    /// カーソルの文字位置を設定
    pub fn set_cursor_pos(&mut self, pos: usize) {
        let char_count = self.text.chars().count();
        self.cursor_char_pos = pos.min(char_count);
        
        // 文字位置からバイト位置に変換
        self.cursor_byte_pos = self.text
            .char_indices()
            .nth(self.cursor_char_pos)
            .map(|(idx, _)| idx)
            .unwrap_or(self.text.len());
    }

    /// 文字を挿入
    pub fn insert_str(&mut self, s: &str) {
        if self.readonly {
            return;
        }

        // 最大文字数チェック
        if let Some(max) = self.max_chars {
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
    pub fn delete_char_before_cursor(&mut self) {
        if self.readonly || self.cursor_byte_pos == 0 {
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
    pub fn delete_char_after_cursor(&mut self) {
        if self.readonly || self.cursor_byte_pos >= self.text.len() {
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
    pub fn move_cursor_to_line_start(&mut self) {
        if !self.multiline {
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
    pub fn move_cursor_to_line_end(&mut self) {
        if !self.multiline {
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

    /// フォーカス状態を取得
    pub fn has_focus(&self) -> bool {
        self.has_focus
    }

    /// フォーカス状態を設定
    pub fn set_focus(&mut self, focus: bool) {
        self.has_focus = focus;
    }

    /// IMEプリエディット状態を取得
    pub fn preedit_state(&self) -> Option<&ImePreEditState> {
        self.preedit_state.as_ref()
    }

    /// IMEプリエディット状態を設定
    pub fn set_preedit_state(&mut self, state: Option<ImePreEditState>) {
        self.preedit_state = state;
    }

    /// 最大文字数を設定
    pub fn with_max_chars(mut self, max: usize) -> Self {
        self.max_chars = Some(max);
        self
    }

    /// 読み取り専用モードを設定
    pub fn with_readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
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