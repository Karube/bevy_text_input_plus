use bevy::prelude::*;
use cosmic_text::FontSystem;

/// フォントメトリクス処理を抽象化するトレイト
pub trait FontMetrics {
    /// 文字列の幅を測定（ピクセル単位）
    fn measure_text_width(&self, text: &str, font_size: f32) -> f32;
    
    /// 指定位置まで文字列の幅を測定（ピクセル単位）
    fn measure_text_width_to_pos(&self, text: &str, char_pos: usize, font_size: f32) -> f32;
    
    /// 行の高さを取得（ピクセル単位）
    fn line_height(&self, font_size: f32) -> f32;
    
    /// X座標から文字位置を取得
    fn x_to_char_pos(&self, text: &str, x: f32, font_size: f32) -> usize;
}

/// cosmic-textを使用したフォントメトリクス実装
pub struct CosmicFontMetrics {
    #[allow(dead_code)]
    font_system: FontSystem,
}

impl Default for CosmicFontMetrics {
    fn default() -> Self {
        Self {
            font_system: FontSystem::new(),
        }
    }
}

impl CosmicFontMetrics {
    pub fn new() -> Self {
        Self::default()
    }
}

impl FontMetrics for CosmicFontMetrics {
    fn measure_text_width(&self, text: &str, font_size: f32) -> f32 {
        if text.is_empty() {
            return 0.0;
        }

        // 暫定的に簡単な幅計算を使用（日本語文字は約1.0倍、ASCII文字は0.6倍）
        let mut width = 0.0;
        for ch in text.chars() {
            if ch.is_ascii() {
                width += font_size * 0.6;
            } else {
                width += font_size * 1.0; // 日本語文字などはフォントサイズと同じ幅
            }
        }
        width
    }

    fn measure_text_width_to_pos(&self, text: &str, char_pos: usize, font_size: f32) -> f32 {
        if text.is_empty() || char_pos == 0 {
            return 0.0;
        }

        // 指定位置までのテキストを取得
        let substring: String = text.chars().take(char_pos).collect();
        self.measure_text_width(&substring, font_size)
    }

    fn line_height(&self, font_size: f32) -> f32 {
        // 一般的な行間はフォントサイズの1.2倍
        font_size * 1.2
    }

    fn x_to_char_pos(&self, text: &str, x: f32, font_size: f32) -> usize {
        if text.is_empty() || x <= 0.0 {
            return 0;
        }

        let mut best_pos = 0;
        let mut best_diff = x;

        // 各文字位置までの幅を計算して最適な位置を見つける
        for (i, _) in text.chars().enumerate() {
            let width = self.measure_text_width_to_pos(text, i + 1, font_size);
            let diff = (width - x).abs();
            
            if diff < best_diff {
                best_diff = diff;
                best_pos = i + 1;
            } else {
                // 差が大きくなったら最適解に達したので終了
                break;
            }
        }

        best_pos
    }
}

/// フォントメトリクス用のリソース
#[derive(Resource)]
pub struct FontMetricsResource {
    metrics: Box<dyn FontMetrics + Send + Sync>,
}

impl Default for FontMetricsResource {
    fn default() -> Self {
        Self {
            metrics: Box::new(CosmicFontMetrics::new()),
        }
    }
}

impl FontMetricsResource {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn metrics(&self) -> &dyn FontMetrics {
        &*self.metrics
    }
}

/// 複数行テキストのレイアウト情報
#[derive(Debug, Clone)]
pub struct TextLayoutInfo {
    /// 行の開始文字位置
    pub line_starts: Vec<usize>,
    /// 行の幅
    pub line_widths: Vec<f32>,
    /// 行数
    pub line_count: usize,
    /// 最大幅
    pub max_width: f32,
}

impl TextLayoutInfo {
    /// テキストとフォントメトリクスからレイアウト情報を計算
    pub fn calculate(text: &str, font_size: f32, metrics: &dyn FontMetrics) -> Self {
        let mut line_starts = vec![0];
        let mut line_widths = Vec::new();
        let mut current_line = String::new();
        let mut char_pos = 0;

        for ch in text.chars() {
            if ch == '\n' {
                // 現在の行の幅を計算
                let width = metrics.measure_text_width(&current_line, font_size);
                line_widths.push(width);
                
                // 次の行の開始位置
                char_pos += 1;
                line_starts.push(char_pos);
                current_line.clear();
            } else {
                current_line.push(ch);
                char_pos += 1;
            }
        }

        // 最後の行を処理
        if !current_line.is_empty() || text.ends_with('\n') {
            let width = metrics.measure_text_width(&current_line, font_size);
            line_widths.push(width);
        }

        let max_width = line_widths.iter().cloned().fold(0.0, f32::max);
        let line_count = line_widths.len();

        Self {
            line_starts,
            line_widths,
            line_count,
            max_width,
        }
    }

    /// 文字位置から行番号を取得
    pub fn char_pos_to_line(&self, char_pos: usize) -> usize {
        for (i, &start) in self.line_starts.iter().enumerate().rev() {
            if char_pos >= start {
                return i;
            }
        }
        0
    }

    /// 文字位置から行内オフセットを取得
    pub fn char_pos_to_line_offset(&self, char_pos: usize) -> usize {
        let line = self.char_pos_to_line(char_pos);
        char_pos - self.line_starts[line]
    }
}