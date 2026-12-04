#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// The 16 ANSI colors.
pub enum Color {
    /// Standard black.
    Black,
    /// Standard red.
    Red,
    /// Standard green.
    Green,
    /// Standard yellow.
    Yellow,
    /// Standard blue.
    Blue,
    /// Standard magenta.
    Magenta,
    /// Standard cyan.
    Cyan,
    /// Standard white.
    White,
    /// Bright black (gray).
    BrightBlack,
    /// Bright red.
    BrightRed,
    /// Bright green.
    BrightGreen,
    /// Bright yellow.
    BrightYellow,
    /// Bright blue.
    BrightBlue,
    /// Bright magenta.
    BrightMagenta,
    /// Bright cyan.
    BrightCyan,
    /// Bright white.
    BrightWhite,
}

impl Color {
    /// The SGR parameter for the color.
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

/// Foreground/background colors plus text attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Style {
    /// The foreground color.
    pub fg: Option<Color>,
    /// The background color.
    pub bg: Option<Color>,
    /// Bold weight.
    pub bold: bool,
    /// Dimmed intensity.
    pub dim: bool,
    /// Italic face.
    pub italic: bool,
    /// Underlined.
    pub underline: bool,
    /// Struck through.
    pub strikethrough: bool,
    /// Swapped colors.
    pub reverse: bool,
}

impl Style {
    /// A plain style.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the foreground.
    pub fn fg(mut self, color: Color) -> Self {
        self.fg = Some(color);
        self
    }

    /// Sets the background.
    pub fn bg(mut self, color: Color) -> Self {
        self.bg = Some(color);
        self
    }

    /// Enables bold.
    pub fn bold(mut self) -> Self {
        self.bold = true;
        self
    }

    /// Enables dim.
    pub fn dim(mut self) -> Self {
        self.dim = true;
        self
    }

    /// Enables italic.
    pub fn italic(mut self) -> Self {
        self.italic = true;
        self
    }

    /// Enables underline.
    pub fn underline(mut self) -> Self {
        self.underline = true;
        self
    }

    /// Enables strikethrough.
    pub fn strikethrough(mut self) -> Self {
        self.strikethrough = true;
        self
    }

    /// Enables reverse video.
    pub fn reverse(mut self) -> Self {
        self.reverse = true;
        self
    }

    /// The opening escape sequence.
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

    /// Wraps text in the style.
    pub fn paint(&self, text: &str) -> String {
        let prefix = self.ansi_prefix();
        if prefix.is_empty() {
            return text.to_string();
        }
        format!("{prefix}\u{1b}[0m{text}")
    }

    /// Whether nothing is set.
    pub fn is_plain(&self) -> bool {
        *self == Self::default()
    }

    /// Overlays another style on top of this one.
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
