//! HTML parsed by html5ever into a tree Picacho owns: its nodes in one
//! `Vec`, linked by index, so a tree is freed in one go (no reference
//! cycles, no recursive drop) and every walk over it can be written without
//! recursion. Mail HTML is untrusted, so a tree is held to `MAX_NODES` (the
//! rest of the document is left unparsed) and `MAX_DEPTH` (deeper nodes
//! are lifted to follow their ancestor at that depth, in document order,
//! as browsers cap nesting).

use html5ever::interface::{ElementFlags, NodeOrText, QuirksMode, TreeSink};
use html5ever::serialize::{Serialize, Serializer, TraversalScope};
use html5ever::tendril::{StrTendril, TendrilSink as _};
use html5ever::{Attribute, QualName};
use std::borrow::Cow;
use std::cell::{Cell, Ref, RefCell};

/// The most nodes a tree holds.
pub const MAX_NODES: usize = 250_000;
/// The deepest a node sits below its document.
pub const MAX_DEPTH: usize = 512;
/// How much of the source is parsed between checks of `MAX_NODES`.
const CHUNK: usize = 64 * 1024;

/// A node's place in its `Dom`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeId(usize);

#[derive(Debug, Clone)]
pub enum NodeData {
    Document,
    Doctype {
        name: StrTendril,
    },
    Text {
        contents: StrTendril,
    },
    Comment {
        contents: StrTendril,
    },
    Element {
        name: QualName,
        attrs: Vec<Attribute>,
        /// A `<template>`'s content: a document fragment of its own,
        /// outside the tree.
        template_contents: Option<NodeId>,
        mathml_annotation_xml_integration_point: bool,
    },
    ProcessingInstruction {
        target: StrTendril,
        contents: StrTendril,
    },
}

#[derive(Debug)]
pub struct Node {
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
    pub data: NodeData,
}

/// A parsed document.
#[derive(Debug)]
pub struct Dom {
    nodes: Vec<Node>,
}

/// A node, read through its tree.
#[derive(Clone, Copy)]
pub struct NodeRef<'a> {
    dom: &'a Dom,
    id: NodeId,
}

impl Dom {
    const DOCUMENT: NodeId = NodeId(0);

    /// `html` parsed as a browser parses a document.
    pub fn parse(html: &str) -> Self {
        let count = std::rc::Rc::new(Cell::new(1));
        let sink = Sink {
            nodes: RefCell::new(vec![Node::new(NodeData::Document)]),
            count: count.clone(),
        };
        let mut parser = html5ever::parse_document(sink, Default::default());
        let mut rest = html;
        while !rest.is_empty() && count.get() < MAX_NODES {
            let mut end = rest.len().min(CHUNK);
            while !rest.is_char_boundary(end) {
                end += 1;
            }
            parser.process(StrTendril::from_slice(&rest[..end]));
            rest = &rest[end..];
        }
        let mut dom = parser.finish();
        dom.flatten();
        dom
    }

    pub fn document(&self) -> NodeRef<'_> {
        self.get(Self::DOCUMENT)
    }

    pub fn get(&self, id: NodeId) -> NodeRef<'_> {
        NodeRef { dom: self, id }
    }

    pub fn node_mut(&mut self, id: NodeId) -> &mut Node {
        &mut self.nodes[id.0]
    }

    /// A new node, in no tree until it's put in a node's `children`.
    pub fn create(&mut self, data: NodeData) -> NodeId {
        self.nodes.push(Node::new(data));
        NodeId(self.nodes.len() - 1)
    }

    /// The document written back as HTML (html5ever's serializer).
    pub fn to_html(&self) -> std::io::Result<String> {
        let mut out = Vec::new();
        html5ever::serialize(
            &mut out,
            &self.document(),
            html5ever::serialize::SerializeOpts::default(),
        )?;
        Ok(String::from_utf8(out).unwrap_or_default())
    }

    /// Holds every root's subtree to `MAX_DEPTH`: the descendants of a
    /// node at that depth follow it, in document order, as its siblings.
    fn flatten(&mut self) {
        let roots: Vec<NodeId> = (0..self.nodes.len())
            .map(NodeId)
            .filter(|&id| {
                self.nodes[id.0].parent.is_none()
                    && matches!(self.nodes[id.0].data, NodeData::Document)
            })
            .collect();
        for root in roots {
            let mut stack = vec![(root, 0usize)];
            while let Some((id, depth)) = stack.pop() {
                if depth + 1 == MAX_DEPTH {
                    let mut lifted = Vec::new();
                    for child in std::mem::take(&mut self.nodes[id.0].children) {
                        let mut under = vec![child];
                        while let Some(n) = under.pop() {
                            let kids = std::mem::take(&mut self.nodes[n.0].children);
                            under.extend(kids.into_iter().rev());
                            self.nodes[n.0].parent = Some(id);
                            lifted.push(n);
                        }
                    }
                    self.nodes[id.0].children = lifted;
                    continue;
                }
                stack.extend(
                    self.nodes[id.0]
                        .children
                        .iter()
                        .map(|&child| (child, depth + 1)),
                );
            }
        }
    }
}

impl Node {
    fn new(data: NodeData) -> Self {
        Self {
            parent: None,
            children: Vec::new(),
            data,
        }
    }
}

impl<'a> NodeRef<'a> {
    pub fn id(self) -> NodeId {
        self.id
    }

    /// The tree it's in, for its other nodes by id.
    pub fn tree(self) -> &'a Dom {
        self.dom
    }

    pub fn node(self) -> &'a Node {
        &self.dom.nodes[self.id.0]
    }

    pub fn data(self) -> &'a NodeData {
        &self.node().data
    }

    pub fn parent(self) -> Option<NodeRef<'a>> {
        self.node().parent.map(|id| self.dom.get(id))
    }

    pub fn children(self) -> impl DoubleEndedIterator<Item = NodeRef<'a>> + ExactSizeIterator {
        let dom = self.dom;
        self.node().children.iter().map(move |&id| dom.get(id))
    }

    pub fn is_element(self) -> bool {
        matches!(self.data(), NodeData::Element { .. })
    }
}

impl PartialEq for NodeRef<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && std::ptr::eq(self.dom, other.dom)
    }
}

impl Eq for NodeRef<'_> {}

impl std::hash::Hash for NodeRef<'_> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

impl std::fmt::Debug for NodeRef<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("NodeRef").field(&self.id).finish()
    }
}

impl Serialize for NodeRef<'_> {
    fn serialize<S: Serializer>(
        &self,
        serializer: &mut S,
        scope: TraversalScope,
    ) -> std::io::Result<()> {
        enum Op<'a> {
            Open(NodeRef<'a>),
            Close(&'a QualName),
        }
        let mut ops: Vec<Op> = match scope {
            TraversalScope::IncludeNode => vec![Op::Open(*self)],
            TraversalScope::ChildrenOnly(_) => self.children().rev().map(Op::Open).collect(),
        };
        while let Some(op) = ops.pop() {
            let node = match op {
                Op::Close(name) => {
                    serializer.end_elem(name.clone())?;
                    continue;
                }
                Op::Open(node) => node,
            };
            match node.data() {
                NodeData::Element { name, attrs, .. } => {
                    serializer
                        .start_elem(name.clone(), attrs.iter().map(|a| (&a.name, &a.value[..])))?;
                    ops.push(Op::Close(name));
                    ops.extend(node.children().rev().map(Op::Open));
                }
                NodeData::Doctype { name, .. } => serializer.write_doctype(name)?,
                NodeData::Text { contents } => serializer.write_text(contents)?,
                NodeData::Comment { contents } => serializer.write_comment(contents)?,
                NodeData::ProcessingInstruction { target, contents } => {
                    serializer.write_processing_instruction(target, contents)?
                }
                NodeData::Document => {}
            }
        }
        Ok(())
    }
}

/// The tree being built, as html5ever's tree builder asks.
struct Sink {
    nodes: RefCell<Vec<Node>>,
    count: std::rc::Rc<Cell<usize>>,
}

impl Sink {
    fn push(&self, data: NodeData) -> NodeId {
        let mut nodes = self.nodes.borrow_mut();
        nodes.push(Node::new(data));
        self.count.set(nodes.len());
        NodeId(nodes.len() - 1)
    }

    fn detach(&self, id: NodeId) {
        let mut nodes = self.nodes.borrow_mut();
        if let Some(parent) = nodes[id.0].parent.take() {
            nodes[parent.0].children.retain(|&c| c != id);
        }
    }

    /// Adds `text` to `before`'s text node where it is one.
    fn merged(&self, before: Option<NodeId>, text: &str) -> bool {
        let mut nodes = self.nodes.borrow_mut();
        match before.map(|id| &mut nodes[id.0].data) {
            Some(NodeData::Text { contents }) => {
                contents.push_slice(text);
                true
            }
            _ => false,
        }
    }

    fn node_of(&self, child: NodeOrText<NodeId>) -> NodeId {
        match child {
            NodeOrText::AppendNode(id) => id,
            NodeOrText::AppendText(contents) => self.push(NodeData::Text { contents }),
        }
    }
}

impl TreeSink for Sink {
    type Handle = NodeId;
    type Output = Dom;
    type ElemName<'a> = Ref<'a, QualName>;

    fn finish(self) -> Dom {
        Dom {
            nodes: self.nodes.into_inner(),
        }
    }

    fn parse_error(&self, _msg: Cow<'static, str>) {}

    fn get_document(&self) -> NodeId {
        Dom::DOCUMENT
    }

    fn elem_name<'a>(&'a self, target: &'a NodeId) -> Ref<'a, QualName> {
        Ref::map(self.nodes.borrow(), |nodes| match &nodes[target.0].data {
            NodeData::Element { name, .. } => name,
            _ => panic!("not an element"),
        })
    }

    fn create_element(&self, name: QualName, attrs: Vec<Attribute>, flags: ElementFlags) -> NodeId {
        let template_contents = flags.template.then(|| self.push(NodeData::Document));
        self.push(NodeData::Element {
            name,
            attrs,
            template_contents,
            mathml_annotation_xml_integration_point: flags.mathml_annotation_xml_integration_point,
        })
    }

    fn create_comment(&self, text: StrTendril) -> NodeId {
        self.push(NodeData::Comment { contents: text })
    }

    fn create_pi(&self, target: StrTendril, data: StrTendril) -> NodeId {
        self.push(NodeData::ProcessingInstruction {
            target,
            contents: data,
        })
    }

    fn append(&self, parent: &NodeId, child: NodeOrText<NodeId>) {
        if let NodeOrText::AppendText(text) = &child {
            let last = self.nodes.borrow()[parent.0].children.last().copied();
            if self.merged(last, text) {
                return;
            }
        }
        let child = self.node_of(child);
        self.detach(child);
        let mut nodes = self.nodes.borrow_mut();
        nodes[child.0].parent = Some(*parent);
        nodes[parent.0].children.push(child);
    }

    fn append_before_sibling(&self, sibling: &NodeId, child: NodeOrText<NodeId>) {
        let Some(parent) = self.nodes.borrow()[sibling.0].parent else {
            return;
        };
        let index = |nodes: &Vec<Node>| {
            nodes[parent.0]
                .children
                .iter()
                .position(|c| c == sibling)
                .unwrap_or(0)
        };
        if let NodeOrText::AppendText(text) = &child {
            let before = {
                let nodes = self.nodes.borrow();
                index(&nodes)
                    .checked_sub(1)
                    .map(|i| nodes[parent.0].children[i])
            };
            if self.merged(before, text) {
                return;
            }
        }
        let child = self.node_of(child);
        self.detach(child);
        let mut nodes = self.nodes.borrow_mut();
        let at = index(&nodes);
        nodes[child.0].parent = Some(parent);
        nodes[parent.0].children.insert(at, child);
    }

    fn append_based_on_parent_node(
        &self,
        element: &NodeId,
        prev_element: &NodeId,
        child: NodeOrText<NodeId>,
    ) {
        if self.nodes.borrow()[element.0].parent.is_some() {
            self.append_before_sibling(element, child);
        } else {
            self.append(prev_element, child);
        }
    }

    fn append_doctype_to_document(
        &self,
        name: StrTendril,
        _public_id: StrTendril,
        _system_id: StrTendril,
    ) {
        let doctype = self.push(NodeData::Doctype { name });
        self.append(&Dom::DOCUMENT, NodeOrText::AppendNode(doctype));
    }

    fn get_template_contents(&self, target: &NodeId) -> NodeId {
        match &self.nodes.borrow()[target.0].data {
            NodeData::Element {
                template_contents: Some(contents),
                ..
            } => *contents,
            _ => panic!("not a template element"),
        }
    }

    fn same_node(&self, x: &NodeId, y: &NodeId) -> bool {
        x == y
    }

    fn set_quirks_mode(&self, _mode: QuirksMode) {}

    fn add_attrs_if_missing(&self, target: &NodeId, attrs: Vec<Attribute>) {
        if let NodeData::Element {
            attrs: existing, ..
        } = &mut self.nodes.borrow_mut()[target.0].data
        {
            for attr in attrs {
                if !existing.iter().any(|e| e.name == attr.name) {
                    existing.push(attr);
                }
            }
        }
    }

    fn remove_from_parent(&self, target: &NodeId) {
        self.detach(*target);
    }

    fn reparent_children(&self, node: &NodeId, new_parent: &NodeId) {
        let mut nodes = self.nodes.borrow_mut();
        let children = std::mem::take(&mut nodes[node.0].children);
        for &child in &children {
            nodes[child.0].parent = Some(*new_parent);
        }
        nodes[new_parent.0].children.extend(children);
    }

    fn is_mathml_annotation_xml_integration_point(&self, target: &NodeId) -> bool {
        matches!(
            self.nodes.borrow()[target.0].data,
            NodeData::Element {
                mathml_annotation_xml_integration_point: true,
                ..
            }
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(dom: &Dom) -> String {
        let mut out = String::new();
        let mut stack = vec![dom.document()];
        while let Some(node) = stack.pop() {
            if let NodeData::Text { contents } = node.data() {
                out.push_str(contents);
            }
            stack.extend(node.children().rev());
        }
        out
    }

    fn depth(dom: &Dom) -> usize {
        let mut deepest = 0;
        let mut stack = vec![(dom.document(), 0)];
        while let Some((node, d)) = stack.pop() {
            deepest = deepest.max(d);
            stack.extend(node.children().map(|c| (c, d + 1)));
        }
        deepest
    }

    #[test]
    fn parses_and_writes_back() {
        let dom = Dom::parse("<p class=a>One <b>two</b></p><!--c-->");
        assert_eq!(
            dom.to_html().unwrap(),
            "<html><head></head><body><p class=\"a\">One <b>two</b></p><!--c--></body></html>"
        );
        let p = dom.document().children().next().unwrap();
        assert!(p.parent().is_some_and(|d| d == dom.document()));
    }

    #[test]
    fn misnested_markup_is_rebuilt() {
        // The adoption agency moves nodes between parents.
        let dom = Dom::parse("<b>1<p>2</b>3</p><table><tr><td>4</td></tr>5</table>");
        assert_eq!(text(&dom), "12354");
        let mut stack = vec![dom.document()];
        while let Some(node) = stack.pop() {
            for child in node.children() {
                assert_eq!(child.parent(), Some(node));
            }
            stack.extend(node.children());
        }
    }

    #[test]
    fn deep_nesting_is_capped_in_order() {
        let html = format!("{}x{}y", "<div>".repeat(5000), "</div>".repeat(5000));
        let dom = Dom::parse(&html);
        assert!(depth(&dom) <= MAX_DEPTH);
        assert_eq!(text(&dom), "xy");
        let html = "<span>a".repeat(3000);
        let dom = Dom::parse(&html);
        assert!(depth(&dom) <= MAX_DEPTH);
        assert_eq!(text(&dom), "a".repeat(3000));
        assert!(dom.to_html().is_ok());
    }

    #[test]
    fn node_count_is_capped() {
        let html = "<i></i>".repeat(MAX_NODES * 2);
        let dom = Dom::parse(&html);
        assert!(dom.nodes.len() < MAX_NODES + CHUNK);
    }

    #[test]
    fn templates_keep_their_content_apart() {
        let dom = Dom::parse("<template><script>x</script></template><p>y</p>");
        assert_eq!(text(&dom), "y");
        assert!(!dom.to_html().unwrap().contains("script>x"));
    }
}
