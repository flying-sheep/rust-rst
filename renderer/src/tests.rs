use document_tree::{Document, HasChildren, elements as e};

use crate::{render_json, render_xml};

const XML_DECL: &str = r#"<?xml version="1.0" encoding="UTF-8"?>"#;

#[test]
fn test_render_xml() {
    let mut s = Vec::new();
    // should probably be lowercase
    let exp = "<Document />";

    render_xml(&Document::default(), &mut s, true).unwrap();
    assert_eq!(std::str::from_utf8(&s).unwrap(), format!("{XML_DECL}{exp}"));

    s.clear();
    render_xml(&Document::default(), &mut s, false).unwrap();
    assert_eq!(std::str::from_utf8(&s).unwrap(), exp);
}

fn doc_with_text() -> Document {
    let emph = e::Emphasis::with_children(vec!["b".into()]);
    let par = e::Paragraph::with_children(vec!["a ".into(), emph.into()]);
    Document::with_children(vec![par.into()])
}

#[test]
fn test_render_json_text() {
    let mut s = Vec::new();
    render_json(&doc_with_text(), &mut s, true).unwrap();
    assert_eq!(
        std::str::from_utf8(&s).unwrap(),
        r#"{"children":[{"type":"Paragraph","children":["a ",{"type":"Emphasis","children":["b"]}]}]}"#
    );
}

#[test]
fn test_render_xml_text() {
    let mut s = Vec::new();
    render_xml(&doc_with_text(), &mut s, false).unwrap();
    assert_eq!(
        // changes here are expected, TODO: actually useful docutils-compatible XML output
        std::str::from_utf8(&s).unwrap(),
        "<Document><children><type>Paragraph</type><children>a </children>\
        <children><type>Emphasis</type><children>b</children></children></children></Document>"
    );
}
