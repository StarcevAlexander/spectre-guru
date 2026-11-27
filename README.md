# spectre-guru

**Spectre.Console-style terminal rendering for Rust** — rich markup with a style stack, ANSI styling for 16 colors and 8 text effects, box-drawn tables with per-column alignment, panels with centered titles, rules, bar charts and hierarchical trees. Zero dependencies.

The output follows Spectre.Console's visual language: markup tags compose like a stack (`[/]` pops the top style, `[/bold]` closes down to a matching tag, `[[` and `]]` escape brackets), tables draw rounded box-drawing borders with visible-width alignment, panels center their titles in the top border.

For CLI tools and status dashboards in Rust that want Spectre-grade output without pulling a dependency tree.

## Install

```toml
[dependencies]
spectre-guru = "0.1"
```

The crate has no dependencies.

## Markup

```rust
use spectre_guru::markup::{plain_text, render};

let rendered = render("[bold red]alert[/]: [on blue]zone[/]");
// "\x1b[1;31m\x1b[0malert\x1b[1m\x1b[0m: \x1b[44m\x1b[0mzone"

assert_eq!(plain_text("[[escaped]]"), "[escaped]");
```

Tags: named colors (`red`, `brightcyan`, ...), `on <color>` for backgrounds, `bold`, `dim`, `italic`, `underline`, `reverse`, `strikethrough`. `[/]` pops one style level; named closes pop down to their tag; nested tags inherit the parent's colors.

## Tables

```rust
use spectre_guru::{Style, Table};
use spectre_guru::style::Color;

let table = Table::new()
    .title("Pets")
    .border(Style::new().fg(Color::Green))
    .column("Name")
    .right_column("Count")
    .row(["Dog", "2"])
    .row(["Cat", "7"]);

print!("{}", table.render(80));
```

Column widths come from the widest visible cell (markup is stripped before measuring), `right_column`/`centered_column` control alignment, and the rounded border is painted with the configured style.

## Panels, rules, bars, trees

```rust
use spectre_guru::{BarChart, Panel, Rule, Tree, TreeNode};

let panel = Panel::new(vec!["hello".into()]).title("Greeting");
print!("{}", panel.render(20));

print!("{}", Rule::titled("Section").render(60));

let chart = BarChart::new().bar("cats", 7).bar("dogs", 2);
print!("{}", chart.render(30));

let tree = Tree::new(TreeNode::new("root").child(TreeNode::new("leaf")));
print!("{}", tree.render());
```

## What is verified

| Layer        | Fixture                                    | Compared                              |
| ------------ | ------------------------------------------ | ------------------------------------- |
| Markup       | plain stripping, nesting, escapes, closes  | segments, styles, plain text, render  |
| Tables       | alignment, widths, markup measuring, title | exact box-drawn lines                 |
| Panels/rules | titles, borders, empty rules               | exact box-drawn lines                 |
| Trees        | corner/tee branches, nested prefixes       | exact guide lines                     |
| Styling      | all colors and effects                     | ANSI prefixes and resets              |

## Differences from Spectre.Console

- **Subset of widgets.** Tables, panels, rules, bar charts and trees are in; live widgets (scrolling tables, promts, exceptions) are out of scope.
- **16 colors.** No truecolor or gradient support yet.
- **No width-aware line wrapping inside cells.** Long cells widen the column.

## License

MIT OR Apache-2.0

Independent implementation inspired by Spectre.Console; not affiliated with Patrik Svensson or the Spectre.Console contributors.
