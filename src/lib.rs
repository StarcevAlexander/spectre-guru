pub mod markup;
pub mod style;
pub mod table;
pub mod tree;

pub use markup::{MarkupSegment, parse_markup, plain_text};
pub use style::{Color, Style};
pub use table::{ColumnAlignment, Table};
pub use tree::Tree;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

pub struct Panel {
    pub title: Option<String>,
    pub border_style: Style,
    pub lines: Vec<String>,
}

impl Panel {
    pub fn new(lines: Vec<String>) -> Self {
        Self {
            title: None,
            border_style: Style::new(),
            lines,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn border(mut self, style: Style) -> Self {
        self.border_style = style;
        self
    }

    pub fn render(&self, width: usize) -> String {
        let inner_width = width.saturating_sub(2).max(1);
        let top = if let Some(title) = &self.title {
            let plain = markup::plain_text(title);
            let body = format!("┤ {plain} ├");
            let body_width = plain.chars().count() + 4;
            let dashes = inner_width.saturating_sub(body_width);
            let left = dashes / 2;
            format!("╭{}{}{}", "─".repeat(left), body, "─".repeat(dashes - left))
        } else {
            format!("╭{}", "─".repeat(inner_width))
        };
        let mut out = vec![self.border_style.paint(&top)];
        for line in &self.lines {
            let visible = markup::plain_text(line).chars().count();
            let padded = format!(
                "│ {line}{} │",
                " ".repeat(inner_width.saturating_sub(visible + 2))
            );
            out.push(self.border_style.paint(&padded));
        }
        out.push(
            self.border_style
                .paint(&format!("╰{}", "─".repeat(inner_width))),
        );
        out.join("\n")
    }
}

pub struct Rule {
    pub title: Option<String>,
    pub style: Style,
}

impl Rule {
    pub fn new() -> Self {
        Self {
            title: None,
            style: Style::new(),
        }
    }

    pub fn titled(title: impl Into<String>) -> Self {
        Self {
            title: Some(title.into()),
            style: Style::new(),
        }
    }

    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    pub fn render(&self, width: usize) -> String {
        let Some(title) = &self.title else {
            return self.style.paint(&"─".repeat(width));
        };
        let plain = markup::plain_text(title);
        let title_width = plain.chars().count().saturating_add(6);
        let dashes = width.saturating_sub(title_width);
        let left = dashes / 2;
        let right = dashes - left;
        self.style.paint(&format!(
            "{}── {plain} ──{}",
            "─".repeat(left),
            "─".repeat(right)
        ))
    }
}

impl Default for Rule {
    fn default() -> Self {
        Self::new()
    }
}

pub struct BarChart {
    pub bars: Vec<(String, f64, Style)>,
}

impl BarChart {
    pub fn new() -> Self {
        Self { bars: Vec::new() }
    }

    pub fn bar(mut self, label: impl Into<String>, value: f64) -> Self {
        self.bars.push((label.into(), value, Style::new()));
        self
    }

    pub fn render(&self, width: usize) -> String {
        let max_value = self
            .bars
            .iter()
            .map(|(_, value, _)| *value)
            .fold(0.0_f64, f64::max);
        let label_width = self
            .bars
            .iter()
            .map(|(label, _, _)| label.chars().count())
            .max()
            .unwrap_or(0);
        let mut out = Vec::new();
        for (label, value, style) in &self.bars {
            let filled = if max_value > 0.0 {
                ((value / max_value) * width as f64).round() as usize
            } else {
                0
            };
            let bar = "█".repeat(filled);
            out.push(format!(
                "{} {bar} {value}",
                style.paint(&format!("{label:>width$} |", width = label_width))
            ));
        }
        out.join("\n")
    }
}

impl Default for BarChart {
    fn default() -> Self {
        Self::new()
    }
}
