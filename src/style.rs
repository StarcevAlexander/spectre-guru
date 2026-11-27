#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    BrightBlack,
    BrightRed,
    BrightGreen,
    BrightYellow,
    BrightBlue,
    BrightMagenta,
    BrightCyan,
    BrightWhite,
}

impl Color {
    pub fn ansi_code(self) -> &'static str {
        match self {
            Color::Black => "30",
            Color::Red => "31",
            Color::Green => "32",
            Color::Yellow => "33",
            Color::Blue => "34",
            Color::Magenta => "35",
            Color::Cyan => "36",
            Color::White => "37",
            Color::BrightBlack => "90",
            Color::BrightRed => "91",
            Color::BrightGreen => "92",
            Color::BrightYellow => "93",
            Color::BrightBlue => "94",
            Color::BrightMagenta => "95",
            Color::BrightCyan => "96",
            Color::BrightWhite => "97",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Style {
    pub fg: Option<Color>,
    pub bg: Option<Color>,
    pub bold: bool,
    pub dim: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub reverse: bool,
}

impl Style {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn fg(mut self, color: Color) -> Self {
        self.fg = Some(color);
        self
    }

    pub fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }

    pub fn bold(mut self) -> Self {
        self.bold = true;
        self
    }

    pub fn dim(mut self) -> Self {
        self.dim = true;
        self
    }

    pub fn italic(mut self) -> Self {
        self.italic = true;
        self
    }

    pub fn underline(mut self) -> Self {
        self.underline = true;
        self
    }

    pub fn strikethrough(mut self) -> Self {
        self.strikethrough = true;
        self
    }

    pub fn reverse(mut self) -> Self {
        self.reverse = true;
        self
    }

    pub fn ansi_prefix(&self) -> String {
        let mut codes: Vec<String> = Vec::new();
        if self.bold {
            codes.push("1".to_string());
        }
        if self.dim {
            codes.push("2".to_string());
        }
        if self.italic {
            codes.push("3".to_string());
        }
        if self.underline {
            codes.push("4".to_string());
        }
        if self.reverse {
            codes.push("7".to_string());
        }
        if self.strikethrough {
            codes.push("9".to_string());
        }
        if let Some(fg) = self.fg {
            codes.push(fg.ansi_code().to_string());
        }
        if let Some(bg) = self.bg {
            let code = bg.ansi_code();
            let bg_code = match code.strip_prefix('9') {
                Some(rest) => format!("10{rest}"),
                None => format!("4{}", &code[1..]),
            };
            codes.push(bg_code);
        }
        if codes.is_empty() {
            String::new()
        } else {
            format!("\u{1b}[{}m", codes.join(";"))
        }
    }

    pub fn paint(&self, text: &str) -> String {
        let prefix = self.ansi_prefix();
        if prefix.is_empty() {
            return text.to_string();
        }
        format!("{prefix}\u{1b}[0m{text}")
    }

    pub fn is_plain(&self) -> bool {
        *self == Self::default()
    }

    pub fn merge(mut self, addition: Style) -> Self {
        if addition.fg.is_some() {
            self.fg = addition.fg;
        }
        if addition.bg.is_some() {
            self.bg = addition.bg;
        }
        self.bold |= addition.bold;
        self.dim |= addition.dim;
        self.italic |= addition.italic;
        self.underline |= addition.underline;
        self.strikethrough |= addition.strikethrough;
        self.reverse |= addition.reverse;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bold_red_prefix() {
        let style = Style::new().fg(Color::Red).bold();
        assert_eq!(style.ansi_prefix(), "\u{1b}[1;31m");
    }

    #[test]
    fn bg_uses_offset_codes() {
        let style = Style::new().bg(Color::Green);
        assert_eq!(style.ansi_prefix(), "\u{1b}[42m");
        let bright = Style::new().bg(Color::BrightGreen);
        assert_eq!(bright.ansi_prefix(), "\u{1b}[102m");
    }

    #[test]
    fn paint_wraps_with_reset() {
        let text = Style::new().fg(Color::Cyan).paint("hi");
        assert_eq!(text, "\u{1b}[36m\u{1b}[0mhi");
    }

    #[test]
    fn plain_style_paints_nothing() {
        assert_eq!(Style::new().paint("hi"), "hi");
    }
}
