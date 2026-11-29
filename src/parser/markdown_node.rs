use crate::parser::{in_line_node::InLineNode, node::Node};

#[derive(Debug, Clone, PartialEq)]
pub enum MarkdownNode {
    Heading {
        level: usize,
        content: Vec<InLineNode>,
    },
    Paragraph(Vec<InLineNode>),
    HorizontalRule,
    Code {
        language: String,
        content: Vec<InLineNode>,
    },
    UnorderedList(Vec<InLineNode>),
    OrderedList(Vec<InLineNode>),
    Blockquote(Vec<MarkdownNode>),
}

impl Node for MarkdownNode {
    fn accept<T>(&self, visitor: &mut dyn super::visitor::NodeVisitor<T>) -> T {
        match self {
            MarkdownNode::Heading { level, content } => visitor.visit_heading(*level, content),
            MarkdownNode::Paragraph(content) => visitor.visit_paragraph(content),
            MarkdownNode::HorizontalRule => visitor.visit_horizontal_rule(),
            MarkdownNode::Code { language, content } => {
                visitor.visit_markdown_code(language, content)
            }
            MarkdownNode::UnorderedList(content) => visitor.visit_unordered_list(content),
            MarkdownNode::OrderedList(content) => visitor.visit_ordered_list(content),
            MarkdownNode::Blockquote(content) => visitor.visit_block_quote(content),
        }
    }
}
