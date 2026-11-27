use crate::markup;
use crate::style::Style;

#[derive(Debug, Clone)]
pub struct TreeNode {
    pub label: String,
    pub style: Style,
    pub children: Vec<TreeNode>,
}

impl TreeNode {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            style: Style::new(),
            children: Vec::new(),
        }
    }

    pub fn styled(label: impl Into<String>, style: Style) -> Self {
        Self {
            label: label.into(),
            style,
            children: Vec::new(),
        }
    }

    pub fn child(mut self, node: TreeNode) -> Self {
        self.children.push(node);
        self
    }
}

#[derive(Debug, Clone)]
pub struct Tree {
    pub root: TreeNode,
    pub guide_style: Style,
}

impl Tree {
    pub fn new(root: TreeNode) -> Self {
        Self {
            root,
            guide_style: Style::new(),
        }
    }

    pub fn guides(mut self, style: Style) -> Self {
        self.guide_style = style;
        self
    }

    pub fn render(&self) -> String {
        let mut lines = vec![self.root.style.paint(&markup::plain_text(&self.root.label))];
        for (index, child) in self.root.children.iter().enumerate() {
            render_child(
                child,
                String::new(),
                index == self.root.children.len() - 1,
                &self.guide_style,
                &mut lines,
            );
        }
        lines.join("\n")
    }
}

fn render_child(
    node: &TreeNode,
    prefix: String,
    last: bool,
    guides: &Style,
    lines: &mut Vec<String>,
) {
    let branch = if last { "└── " } else { "├── " };
    let label = markup::plain_text(&node.label);
    lines.push(format!(
        "{}{}{}",
        guides.paint(&prefix),
        guides.paint(branch),
        node.style.paint(&label)
    ));
    for (index, grandchild) in node.children.iter().enumerate() {
        render_child(
            grandchild,
            format!(
                "{}{}",
                guides.paint(&prefix),
                guides.paint(if last { "    " } else { "│   " })
            ),
            index == node.children.len() - 1,
            guides,
            lines,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_root_and_nested_branches() {
        let tree = Tree::new(
            TreeNode::new("root")
                .child(TreeNode::new("first"))
                .child(TreeNode::new("second").child(TreeNode::new("deep"))),
        );
        let rendered = tree.render();
        let lines: Vec<&str> = rendered.split('\n').collect();
        assert_eq!(lines[0], "root");
        assert_eq!(lines[1], "├── first");
        assert_eq!(lines[2], "└── second");
        assert_eq!(lines[3], "    └── deep");
    }

    #[test]
    fn last_child_uses_corner_and_blank_prefix() {
        let tree = Tree::new(
            TreeNode::new("root").child(TreeNode::new("only").child(TreeNode::new("leaf"))),
        );
        let rendered = tree.render();
        assert!(rendered.contains("└── only"));
        assert!(rendered.contains("    └── leaf"));
        assert!(!rendered.contains("│"));
    }

    #[test]
    fn labels_are_stripped_of_markup() {
        let tree = Tree::new(TreeNode::new("[red]hot[/]").child(TreeNode::new("cold")));
        let rendered = tree.render();
        assert!(rendered.contains("hot"));
        assert!(!rendered.contains("[red]"));
    }
}
