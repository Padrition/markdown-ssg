use crate::{
    parser::{
        in_line_node::InLineNode, markdown_node::MarkdownNode, node::Node, visitor::NodeVisitor,
    },
    transformer::html_node::{Display, HtmlNode},
};

pub struct HtmlAstTransformer;

impl HtmlAstTransformer {
    pub fn transform(&mut self, node: &MarkdownNode) -> HtmlNode {
        node.accept(self)
    }

    fn transform_in_line(&mut self, nodes: &[InLineNode]) -> Vec<HtmlNode> {
        nodes.iter().map(|n| n.accept(self)).collect()
    }
}

impl NodeVisitor<HtmlNode> for HtmlAstTransformer {
    fn visit_text(&mut self, text: &str) -> HtmlNode {
        HtmlNode::Text(text.to_owned())
    }

    fn visit_emphasis(&mut self, content: &[InLineNode]) -> HtmlNode {
        HtmlNode::Element {
            tag: String::from("em"),
            attrs: None,
            children: self.transform_in_line(content),
            display: Display::Inline,
        }
    }

    fn visit_strong(&mut self, content: &[InLineNode]) -> HtmlNode {
        HtmlNode::Element {
            tag: String::from("strong"),
            attrs: None,
            children: self.transform_in_line(content),
            display: Display::Inline,
        }
    }

    fn visit_strikethrough(&mut self, content: &[InLineNode]) -> HtmlNode {
        HtmlNode::Element {
            tag: String::from("del"),
            attrs: None,
            children: self.transform_in_line(content),
            display: Display::Inline,
        }
    }

    fn visit_heading(&mut self, level: usize, content: &[InLineNode]) -> HtmlNode {
        HtmlNode::Element {
            tag: format!("h{level}"),
            attrs: None,
            children: self.transform_in_line(content),
            display: Display::Block,
        }
    }

    fn visit_paragraph(&mut self, content: &[InLineNode]) -> HtmlNode {
        HtmlNode::Element {
            tag: String::from("p"),
            attrs: None,
            children: self.transform_in_line(content),
            display: Display::Block,
        }
    }

    fn visit_link(&mut self, content: &[InLineNode], dest: &str) -> HtmlNode {
        HtmlNode::Element {
            tag: String::from("a"),
            attrs: Some(vec![("href".to_owned(), dest.to_owned())]),
            children: self.transform_in_line(content),
            display: Display::Inline,
        }
    }

    fn visit_break_line(&mut self) -> HtmlNode {
        HtmlNode::Element {
            tag: String::from("br"),
            attrs: None,
            children: vec![],
            display: Display::Void,
        }
    }

    fn visit_horizontal_rule(&mut self) -> HtmlNode {
        HtmlNode::Element {
            tag: String::from("hr"),
            attrs: None,
            children: vec![],
            display: Display::Block,
        }
    }

    fn visit_in_line_code(&mut self, content: &[InLineNode]) -> HtmlNode {
        HtmlNode::Element {
            tag: String::from("code"),
            attrs: None,
            children: self.transform_in_line(content),
            display: Display::Inline,
        }
    }

    fn visit_markdown_code(&mut self, language: &str, content: &[InLineNode]) -> HtmlNode {
        let inner = HtmlNode::Element {
            tag: String::from("code"),
            attrs: Some(vec![("class".to_owned(), format!("language-{language}"))]),
            children: self.transform_in_line(content),
            display: Display::Inline,
        };

        HtmlNode::Element {
            tag: String::from("pre"),
            attrs: None,
            children: vec![inner],
            display: Display::Block,
        }
    }

    fn visit_unordered_list(&mut self, content: &[InLineNode]) -> HtmlNode {
        HtmlNode::Element {
            tag: String::from("ul"),
            attrs: None,
            children: self.transform_in_line(content),
            display: Display::Block,
        }
    }

    fn visit_unordered_list_element(
        &mut self,
        content: &[InLineNode],
        nested_list: &Option<Box<MarkdownNode>>,
    ) -> HtmlNode {
        let nested_html = nested_list.as_deref().map(|x| match x {
            MarkdownNode::UnorderedList(in_line_nodes) => self.visit_unordered_list(in_line_nodes),
            _ => panic!("Expected unordered list"),
        });

        let mut children = self.transform_in_line(content);
        if let Some(nested_nodes) = nested_html {
            children.push(nested_nodes);
        }

        HtmlNode::Element {
            tag: String::from("li"),
            attrs: None,
            children: children,
            display: Display::Block,
        }
    }

    fn visit_ordered_list(&mut self, content: &[InLineNode]) -> HtmlNode {
        HtmlNode::Element {
            tag: String::from("ol"),
            attrs: None,
            children: self.transform_in_line(content),
            display: Display::Block,
        }
    }

    fn visit_ordered_list_element(
        &mut self,
        content: &[InLineNode],
        nested_list: &Option<Box<MarkdownNode>>,
    ) -> HtmlNode {
        let nested_html = nested_list.as_deref().map(|x| match x {
            MarkdownNode::OrderedList(in_line_nodes) => self.visit_ordered_list(in_line_nodes),
            _ => panic!("Expected ordered list"),
        });

        let mut children = self.transform_in_line(content);
        if let Some(nested_nodes) = nested_html {
            children.push(nested_nodes);
        }

        HtmlNode::Element {
            tag: String::from("li"),
            attrs: None,
            children: children,
            display: Display::Block,
        }
    }

    fn visit_block_quote(&mut self, content: &[MarkdownNode]) -> HtmlNode {
        let children = content.iter().map(|node| node.accept(self)).collect();

        HtmlNode::Element {
            tag: String::from("blockquote"),
            attrs: None,
            children: children,
            display: Display::Block,
        }
    }

    fn visit_image(&mut self, path: &str, alt: &str) -> HtmlNode {
        let attrs = vec![
            (String::from("src"), path.to_owned()),
            (String::from("alt"), alt.to_owned()),
        ];
        HtmlNode::Element {
            tag: String::from("img"),
            attrs: Some(attrs),
            children: vec![],
            display: Display::Void,
        }
    }
}
