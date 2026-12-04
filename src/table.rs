use crate::markup;
use crate::style::Style;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Cell alignment inside a column.
pub enum ColumnAlignment {
    /// Flush left.
    Left,
    /// Centered.
    Center,
    /// Flush right.
    Right,
}

/// One table column.
#[derive(Debug, Clone)]
pub struct Column {
    /// The header text.
    pub header: String,
    /// The cell alignment.
    pub alignment: ColumnAlignment,
    /// The fixed width, if set.
    pub width: Option<usize>,
}

/// One table row of cells.
#[derive(Debug, Clone)]
pub struct Row {
    /// The cell texts.
    pub cells: Vec<String>,
}

/// A bordered table with aligned columns.
#[derive(Debug, Clone, Default)]
pub struct Table {
    /// The table title.
    pub title: Option<String>,
    /// The border style.
    pub border_style: Style,
    /// The column definitions.
    pub columns: Vec<Column>,
    /// The data rows.
    pub rows: Vec<Row>,
}

impl Table {
    /// An empty table.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the title.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the border style.
    pub fn border(mut self, style: Style) -> Self {
        self.border_style = style;
        self
    }

    /// Adds a left-aligned column.
    pub fn column(mut self, header: impl Into<String>) -> Self {
        self.columns.push(Column {
            header: header.into(),
            alignment: ColumnAlignment::Left,
            width: None,
        });
        self
    }

    /// Adds a right-aligned column.
    pub fn right_column(mut self, header: impl Into<String>) -> Self {
        self.columns.push(Column {
            header: header.into(),
            alignment: ColumnAlignment::Right,
            width: None,
        });
        self
    }

    /// Adds a centered column.
    pub fn centered_column(mut self, header: impl Into<String>) -> Self {
        self.columns.push(Column {
            header: header.into(),
            alignment: ColumnAlignment::Center,
            width: None,
        });
        self
    }

    /// Adds a data row.
    pub fn row<I: IntoIterator<Item = impl Into<String>>>(mut self, cells: I) -> Self {
        self.rows.push(Row {
            cells: cells.into_iter().map(Into::into).collect(),
        });
        self
    }

    fn column_widths(&self) -> Vec<usize> {
        self.columns
            .iter()
            .enumerate()
            .map(|(index, column)| {
                column
                    .width
                    .unwrap_or_else(|| {
                        let header_width = markup::plain_text(&column.header).chars().count();
                        let max_cell = self
                            .rows
                            .iter()
                            .map(|row| {
                                row.cells
                                    .get(index)
                                    .map(|cell| markup::plain_text(cell).chars().count())
                                    .unwrap_or(0)
                            })
                            .max()
                            .unwrap_or(0);
                        header_width.max(max_cell)
                    })
                    .max(3)
            })
            .collect()
    }

    /// Renders the table with borders and alignment.
    pub fn render(&self, _width: usize) -> String {
        if self.columns.is_empty() {
            return String::new();
        }
        let widths = self.column_widths();
        let total: usize = widths.iter().sum::<usize>() + (widths.len() + 1) * 2;
        let border = self.border_style;
        let mut out = Vec::new();

        let top = if let Some(title) = &self.title {
            let plain = markup::plain_text(title);
            let body = format!("┤ {plain} ├");
            let body_width = plain.chars().count() + 4;
            let dashes = total.saturating_sub(body_width);
            let left = dashes / 2;
            format!(
                "╭{}{}{}┐",
                "─".repeat(left),
                body,
                "─".repeat(dashes - left)
            )
        } else {
            format!("╭{}┐", "─".repeat(total - 2))
        };
        out.push(border.paint(&top));

        let mut header = String::from("│");
        for (index, column) in self.columns.iter().enumerate() {
            let text = markup::plain_text(&column.header);
            header.push_str(&format!(
                " {} │",
                align(&text, widths[index], column.alignment)
            ));
        }
        out.push(border.paint(&header));

        let separator_cells: Vec<String> =
            widths.iter().map(|width| "─".repeat(width + 2)).collect();
        out.push(border.paint(&format!("├{}┤", separator_cells.join("┼"))));

        for row in &self.rows {
            let mut line = String::from("│");
            for (index, column) in self.columns.iter().enumerate() {
                let cell = row.cells.get(index).map(String::as_str).unwrap_or("");
                line.push_str(&format!(
                    " {} │",
                    align(cell, widths[index], column.alignment)
                ));
            }
            out.push(border.paint(&line));
        }

        let bottom_cells: Vec<String> = widths.iter().map(|width| "─".repeat(width + 2)).collect();
        out.push(border.paint(&format!("╰{}╯", bottom_cells.join("┴"))));
        out.join("\n")
    }
}

fn align(text: &str, width: usize, alignment: ColumnAlignment) -> String {
    let visible = markup::plain_text(text).chars().count();
    let padding = width.saturating_sub(visible);
    match alignment {
        ColumnAlignment::Left => format!("{text}{}", " ".repeat(padding)),
        ColumnAlignment::Right => format!("{}{text}", " ".repeat(padding)),
        ColumnAlignment::Center => {
            let left = padding / 2;
            let right = padding - left;
            format!("{}{text}{}", " ".repeat(left), " ".repeat(right))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::Color;

    #[test]
    fn renders_header_separator_and_rows() {
        let table = Table::new()
            .column("Foo")
            .right_column("Bar")
            .row(["one", "1"])
            .row(["two thousand", "2000"]);
        let rendered = table.render(80);
        assert!(rendered.contains("Foo"));
        assert!(rendered.contains("│ one          │    1 │"));
        assert!(rendered.contains("│ two thousand │ 2000 │"));
        assert!(rendered.contains("├──────────────┼──────┤"));
    }

    #[test]
    fn title_is_centered_in_top_border() {
        let table = Table::new().title("Pets").column("Name").row(["Dog"]);
        let rendered = table.render(80);
        assert!(rendered.contains("┤ Pets ├"));
    }

    #[test]
    fn markup_is_counted_by_visible_width() {
        let table = Table::new().column("Name").row(["[red]fox[/]"]);
        let rendered = table.render(80);
        assert!(rendered.contains("fox"));
        assert!(!rendered.contains("  fox "));
    }

    #[test]
    fn border_style_is_applied() {
        let table = Table::new()
            .border(Style::new().fg(Color::Green))
            .column("A")
            .row(["b"]);
        let rendered = table.render(80);
        assert!(rendered.contains("\u{1b}[32m"));
    }

    #[test]
    fn centered_column_pads_both_sides() {
        let table = Table::new().centered_column("M").row(["x"]);
        let rendered = table.render(80);
        assert!(rendered.contains("│  x  │"));
    }
}
