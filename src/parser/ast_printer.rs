use crate::parser::{
    in_line_node::InLineNode, markdown_node::MarkdownNode, node::Node, visitor::NodeVisitor,
};

pub struct AstPrinter;

impl AstPrinter {
    pub fn print(&mut self, node: &MarkdownNode) -> String {
        node.accept(self)
    }

    fn print_in_line(&mut self, nodes: &[InLineNode]) -> String {
        nodes
            .iter()
            .map(|n| n.accept(self))
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn parenthesize(&mut self, name: &str, children: &[InLineNode]) -> String {
        format!("({name} {})", self.print_in_line(children))
    }
}

impl NodeVisitor<String> for AstPrinter {
    fn visit_text(&mut self, text: &str) -> String {
        format!("\"{text}\"")
    }

    fn visit_emphasis(&mut self, content: &[InLineNode]) -> String {
        self.parenthesize("em", content)
    }

    fn visit_strong(&mut self, content: &[InLineNode]) -> String {
        self.parenthesize("strong", content)
    }

    fn visit_strikethrough(&mut self, content: &[InLineNode]) -> String {
        self.parenthesize("strike", content)
    }

    fn visit_heading(&mut self, level: usize, content: &[InLineNode]) -> String {
        format!("(heading level={} {})", level, self.print_in_line(content))
    }

    fn visit_paragraph(&mut self, content: &[InLineNode]) -> String {
        format!("(paragraph {})", self.print_in_line(content))
    }

    fn visit_link(&mut self, content: &[InLineNode], dest: &str) -> String {
        self.parenthesize(&format!("a {dest}"), content)
    }

    fn visit_break_line(&mut self) -> String {
        self.parenthesize("br", &[])
    }

    fn visit_horizontal_rule(&mut self) -> String {
        self.parenthesize("hr", &[])
    }

    fn visit_in_line_code(&mut self, content: &[InLineNode]) -> String {
        self.parenthesize("code", content)
    }

    fn visit_markdown_code(&mut self, language: &str, content: &[InLineNode]) -> String {
        self.parenthesize(&format!("{language}code block"), content)
    }

    fn visit_unordered_list(&mut self, content: &[InLineNode]) -> String {
        self.parenthesize("unordered list", content)
    }

    fn visit_unordered_list_element(
        &mut self,
        content: &[InLineNode],
        nested_list: &Option<Box<MarkdownNode>>,
    ) -> String {
        format!(
            "\n(unordered list \n({})\n[{:#?}\n])",
            self.print_in_line(content),
            nested_list
        )
    }

    fn visit_ordered_list_element(
        &mut self,
        content: &[InLineNode],
        nested_list: &Option<Box<MarkdownNode>>,
    ) -> String {
        format!(
            "\n(ordered list \n({})\n[{:#?}\n])",
            self.print_in_line(content),
            nested_list
        )
    }

    fn visit_ordered_list(&mut self, content: &[InLineNode]) -> String {
        self.parenthesize("ordered list", content)
    }

    fn visit_block_quote(&mut self, content: &[MarkdownNode]) -> String {
        format!("\n(blockquote {:#?})", content)
    }

    fn visit_image(&mut self, path: &str, alt: &str) -> String {
        format!("\n(image {alt} {path})")
    }
}
