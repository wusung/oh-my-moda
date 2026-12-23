//! 終端顏色與文字樣式（REQ-315 FR-315-01）。顏色只在這裡定義，SGR 也只由這裡產生，
//! 供日後 `/theme`（REQ-083）替換。
//!
//! 一般文字與助手的 `●` 用終端的預設前景色，因此沒有對應的 [`Color`]。

use std::io::IsTerminal;

/// 深色主題的顏色。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    /// 次要：完成列、括號內文字、提示文字、工作中的輸入提示。
    Muted,
    /// 上下分隔線。
    Divider,
    /// 使用者訊息的底色。
    MessageBackground,
    /// 使用者訊息的文字。
    MessageText,
    /// 強調：進度列的符號與動詞。
    Accent,
    /// 程式碼。
    Code,
    /// 成功的工具標記。
    Success,
    /// 失敗的工具標記、錯誤訊息、bypass 模式。
    Error,
    /// 差異中新增列的行號與 `+`。
    DiffAdded,
    /// 差異中刪除列的行號與 `-`。
    DiffRemoved,
    /// 新增列的底色。
    DiffAddedBackground,
    /// 刪除列的底色。
    DiffRemovedBackground,
    /// 模式列：accept edits。
    ModeAcceptEdits,
    /// 模式列：auto。
    ModeAuto,
    /// 模式列：plan。
    ModePlan,
}

impl Color {
    pub const ALL: [Color; 15] = [
        Color::Muted,
        Color::Divider,
        Color::MessageBackground,
        Color::MessageText,
        Color::Accent,
        Color::Code,
        Color::Success,
        Color::Error,
        Color::DiffAdded,
        Color::DiffRemoved,
        Color::DiffAddedBackground,
        Color::DiffRemovedBackground,
        Color::ModeAcceptEdits,
        Color::ModeAuto,
        Color::ModePlan,
    ];

    /// （24 位元, 256 色, 16 色的前景 SGR）。16 色沒有底色，訊息文字因此也用預設前景色。
    fn values(self) -> ((u8, u8, u8), u8, Option<u8>) {
        match self {
            Color::Muted => ((168, 168, 168), 248, Some(90)),
            Color::Divider => ((136, 136, 136), 244, Some(90)),
            Color::MessageBackground => ((50, 50, 50), 236, None),
            Color::MessageText => ((255, 255, 255), 231, None),
            Color::Accent => ((215, 119, 87), 174, Some(33)),
            Color::Code => ((177, 185, 249), 147, Some(94)),
            Color::Success => ((78, 186, 101), 71, Some(32)),
            Color::Error => ((255, 107, 128), 211, Some(91)),
            // 差異的 256 色照 Claude Code 2.1.357 實測，不是最接近的顏色。
            Color::DiffAdded => ((120, 225, 120), 114, Some(32)),
            Color::DiffRemoved => ((225, 115, 115), 174, Some(31)),
            Color::DiffAddedBackground => ((2, 40, 0), 22, None),
            Color::DiffRemovedBackground => ((61, 1, 0), 52, None),
            Color::ModeAcceptEdits => ((175, 135, 255), 141, Some(95)),
            Color::ModeAuto => ((255, 193, 7), 214, Some(93)),
            Color::ModePlan => ((72, 150, 140), 66, Some(36)),
        }
    }
}

/// 終端支援的顏色。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorDepth {
    /// 不輸出任何樣式。
    #[default]
    None,
    Ansi16,
    Ansi256,
    TrueColor,
}

impl ColorDepth {
    /// 依環境變數的值判定；`terminal`＝輸出是終端。
    pub fn detect(terminal: bool, no_color: Option<&str>, colorterm: Option<&str>, term: Option<&str>) -> Self {
        if !terminal || no_color.is_some_and(|v| !v.is_empty()) {
            ColorDepth::None
        } else if matches!(colorterm, Some("truecolor" | "24bit")) {
            ColorDepth::TrueColor
        } else if term.is_some_and(|t| t.contains("256color")) {
            ColorDepth::Ansi256
        } else {
            ColorDepth::Ansi16
        }
    }

    /// stdout 的顏色能力。
    pub fn for_stdout() -> Self {
        let var = |name| std::env::var_os(name).map(|v| v.to_string_lossy().into_owned());
        let (no_color, colorterm, term) = (var("NO_COLOR"), var("COLORTERM"), var("TERM"));
        Self::detect(std::io::stdout().is_terminal(), no_color.as_deref(), colorterm.as_deref(), term.as_deref())
    }
}

/// 一段文字的樣式；預設值＝終端的預設樣式。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Style {
    pub bold: bool,
    pub dim: bool,
    pub italic: bool,
    pub underline: bool,
    pub foreground: Option<Color>,
    pub background: Option<Color>,
}

impl Style {
    /// 開始這個樣式的 SGR；沒有樣式時為空字串。
    pub fn sgr(self, depth: ColorDepth) -> String {
        if depth == ColorDepth::None {
            return String::new();
        }
        let flags = [(self.bold, "1"), (self.dim, "2"), (self.italic, "3"), (self.underline, "4")];
        let mut codes: Vec<String> = flags.iter().filter(|(on, _)| *on).map(|(_, code)| code.to_string()).collect();
        codes.extend(self.foreground.and_then(|c| color_code(c, depth, false)));
        codes.extend(self.background.and_then(|c| color_code(c, depth, true)));
        if codes.is_empty() { String::new() } else { format!("\x1b[{}m", codes.join(";")) }
    }

    /// 把樣式加在 `text` 前後；結尾一律重設。
    pub fn paint(self, text: &str, depth: ColorDepth) -> String {
        let sgr = self.sgr(depth);
        if sgr.is_empty() || text.is_empty() { text.to_string() } else { format!("{sgr}{text}\x1b[0m") }
    }
}

fn color_code(color: Color, depth: ColorDepth, background: bool) -> Option<String> {
    let ((r, g, b), indexed, basic) = color.values();
    let layer = if background { 48 } else { 38 };
    match depth {
        ColorDepth::None => None,
        ColorDepth::Ansi16 if background => None,
        ColorDepth::Ansi16 => basic.map(|code| code.to_string()),
        ColorDepth::Ansi256 => Some(format!("{layer};5;{indexed}")),
        ColorDepth::TrueColor => Some(format!("{layer};2;{r};{g};{b}")),
    }
}

#[cfg(test)]
mod tests;
