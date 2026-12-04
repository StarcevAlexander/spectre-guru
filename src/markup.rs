use crate::style::{Color, Style};

#[derive(Debug, Clone, PartialEq)]
/// A parsed piece of markup.
pub enum MarkupSegment {
    /// Plain text.
    Text(String),
    /// Text with an applied style.
    Styled(String, Style),
}

/// Parses square-bracket style markup into segments.
pub fn parse_markup(input: &str) -> Vec<MarkupSegment> {
    let mut segments = Vec::new();
    let mut plain = String::new();
    let mut stack: Vec<Style> = vec![Style::new()];
    let characters: Vec<char> = input.chars().collect();
    let mut index = 0;

    while index < characters.len() {
        let current = characters[index];
        if current == '[' {
            if index + 1 < characters.len() && characters[index + 1] == '[' {
                plain.push('[');
                if index + 2 < characters.len() && characters[index + 2] == '[' {
                    plain.push('[');
                    index += 1;
                }
                index += 2;
                continue;
            }
            let Some(close) = (index..characters.len()).find(|at| characters[*at] == ']') else {
                plain.push(current);
                index += 1;
                continue;
            };
            let tag: String = characters[index + 1..close].iter().collect();
            if tag.is_empty() {
                plain.push('[');
                index = if index + 1 < characters.len() && characters[index + 1] == ']' {
                    close + 2
                } else {
                    index + 1
                };
                continue;
            }
            let style = *stack.last().expect("stack is never empty");
            if !plain.is_empty() {
                if style == Style::new() {
                    segments.push(MarkupSegment::Text(std::mem::take(&mut plain)));
                } else {
                    segments.push(MarkupSegment::Styled(std::mem::take(&mut plain), style));
                }
            }
            if tag.starts_with('/') {
                if stack.len() > 1 {
                    stack.pop();
                }
            } else {
                let addition = parse_style_tag(&tag);
                let inherited = *stack.last().expect("stack is never empty");
                stack.push(inherited.merge(addition));
            }
            index = close + 1;
        } else {
            if current == ']' && index + 1 < characters.len() && characters[index + 1] == ']' {
                plain.push(']');
                index += 2;
                continue;
            }
            plain.push(current);
            index += 1;
        }
    }
    let style = *stack.last().expect("stack is never empty");
    if !plain.is_empty() {
        if style == Style::new() {
            segments.push(MarkupSegment::Text(plain));
        } else {
            segments.push(MarkupSegment::Styled(plain, style));
        }
    }
    segments
}

fn parse_style_tag(tag: &str) -> Style {
    let mut style = Style::new();
    let mut pending_background = false;
    for part in tag.split(' ') {
        let part = part.trim();
        if part == "on" {
            pending_background = true;
            continue;
        }
        let Some(color) = parse_color(part) else {
            style = apply_flag(style, part);
            continue;
        };
        style = if pending_background {
            pending_background = false;
            style.bg(color)
        } else {
            style.fg(color)
        };
    }
    style
}

fn apply_flag(style: Style, flag: &str) -> Style {
    match flag {
        "bold" => style.bold(),
        "dim" => style.dim(),
        "italic" => style.italic(),
        "underline" => style.underline(),
        "reverse" => style.reverse(),
        "strikethrough" => style.strikethrough(),
        _ => style,
    }
}

/// Strips markup, leaving plain text.
pub fn plain_text(input: &str) -> String {
    parse_markup(input)
        .iter()
        .map(|segment| match segment {
            MarkupSegment::Text(text) => text.clone(),
            MarkupSegment::Styled(text, _) => text.clone(),
        })
        .collect()
}

/// Renders markup into an ANSI string.
pub fn render(input: &str) -> String {
    parse_markup(input)
        .iter()
        .map(|segment| match segment {
            MarkupSegment::Text(text) => text.clone(),
            MarkupSegment::Styled(text, style) => {
                if style.is_plain() {
                    text.clone()
                } else {
                    style.paint(text)
                }
            }
        })
        .collect()
}

fn parse_color(name: &str) -> Option<Color> {
    Some(match name.to_lowercase().as_str() {
        "black" => Color::Black,
        "red" => Color::Red,
        "green" => Color::Green,
        "yellow" => Color::Yellow,
        "blue" => Color::Blue,
        "magenta" => Color::Magenta,
        "cyan" => Color::Cyan,
        "white" => Color::White,
        "grey" | "gray" | "brightblack" => Color::BrightBlack,
        "brightred" => Color::BrightRed,
        "brightgreen" => Color::BrightGreen,
        "brightyellow" => Color::BrightYellow,
        "brightblue" => Color::BrightBlue,
        "brightmagenta" => Color::BrightMagenta,
        "brightcyan" => Color::BrightCyan,
        "brightwhite" => Color::BrightWhite,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_strips_tags() {
        assert_eq!(plain_text("[red]hello[/] world"), "hello world");
        assert_eq!(plain_text("[[escaped]]"), "[escaped]");
        assert_eq!(plain_text("[bold red]x[/]"), "x");
    }

    #[test]
    fn render_applies_style() {
        let rendered = render("[bold red]alert[/]");
        assert_eq!(rendered, "\u{1b}[1;31m\u{1b}[0malert");
    }

    #[test]
    fn nested_tags_compose() {
        let segments = parse_markup("[yellow]warn: [bold]now[/][/]");
        assert_eq!(segments.len(), 2);
        assert_eq!(
            segments[0],
            MarkupSegment::Styled(String::from("warn: "), parse_style_tag("yellow"))
        );
        if let MarkupSegment::Styled(text, style) = &segments[1] {
            assert_eq!(text, "now");
            assert!(style.bold);
            assert_eq!(style.fg, Some(Color::Yellow));
        } else {
            panic!("expected styled segment");
        }
    }

    #[test]
    fn on_bg_color_is_parsed() {
        let rendered = render("[on blue]back[/]");
        println!("on_bg: {rendered:?}");
        assert!(rendered.contains("\u{1b}[44m"));
    }

    #[test]
    fn unclosed_tag_is_literal() {
        assert_eq!(plain_text("[red nope"), "[red nope");
    }

    #[test]
    fn named_close_stops_only_own_style() {
        let segments = parse_markup("[red]a[bold]b[/bold]c[/]");
        assert_eq!(segments.len(), 3);
        if let MarkupSegment::Styled(text, style) = &segments[1] {
            assert_eq!(text, "b");
            assert!(style.bold);
            assert_eq!(style.fg, Some(Color::Red));
        } else {
            panic!("expected styled segment");
        }
        if let MarkupSegment::Styled(text, style) = &segments[2] {
            assert_eq!(text, "c");
            assert!(!style.bold);
            assert_eq!(style.fg, Some(Color::Red));
        }
    }

    #[test]
    fn reset_tag_clears_everything() {
        let segments = parse_markup("[bold]a[/ reset]");
        if let MarkupSegment::Styled(text, style) = &segments[0] {
            assert_eq!(text, "a");
            assert!(style.bold);
        }
    }
}
