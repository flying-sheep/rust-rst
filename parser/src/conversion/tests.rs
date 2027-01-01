use document_tree::{
    Element, HasChildren, element_categories as c, elements as e, extra_attributes::ExtraAttributes,
};

use crate::parse;

fn ssubel_to_section(ssubel: &c::StructuralSubElement) -> &e::Section {
    match ssubel {
        c::StructuralSubElement::SubStructure(b) => match b.as_ref() {
            c::SubStructure::Section(s) => s,
            c => panic!("Expected section, not {c:?}"),
        },
        c => panic!("Expected SubStructure, not {c:?}"),
    }
}

fn ssubel_to_body_element(ssubel: &c::StructuralSubElement) -> &c::BodyElement {
    match ssubel {
        c::StructuralSubElement::SubStructure(b) => match b.as_ref() {
            c::SubStructure::BodyElement(b) => b,
            c => panic!("Expected BodyElement, not {c:?}"),
        },
        c => panic!("Expected SubStructure, not {c:?}"),
    }
}

#[test]
fn generic_admonition() {
    for name in ["admonition", "Admonition"] {
        let doc = parse(&format!(".. {name}:: My Title\n\n   Text.\n")).unwrap();
        let c::BodyElement::Admonition(node) = ssubel_to_body_element(&doc.children()[0]) else {
            panic!("expected an admonition");
        };
        assert_eq!(node.classes(), &["admonition-my-title"]);
        let expected: Vec<c::SubTopic> = vec![
            e::Title::with_children(vec!["My Title".into()]).into(),
            e::Paragraph::with_children(vec!["Text.".into()]).into(),
        ];
        assert_eq!(node.children(), &expected);
    }
}

fn body_element_to_image(bodyel: &c::BodyElement) -> &e::Image {
    match bodyel {
        c::BodyElement::Image(i) => i,
        c => panic!("Expected Image, not {c:?}"),
    }
}

const SECTIONS: &str = "\
Intro before first section title

Level 1
*******

-------
Level 2
-------

Level 3
=======

L1 again
********

L3 again, skipping L2
=====================
";

#[test]
fn convert_skipped_section() {
    let doctree = parse(SECTIONS).unwrap();
    let lvl0 = doctree.children();
    assert_eq!(
        lvl0.len(),
        3,
        "Should be a paragraph and 2 sections: {lvl0:?}"
    );

    assert_eq!(
        lvl0[0],
        e::Paragraph::with_children(vec!["Intro before first section title".to_owned().into()])
            .into(),
        "The intro text should fit"
    );

    let lvl1_a = ssubel_to_section(&lvl0[1]).children();
    assert_eq!(
        lvl1_a.len(),
        2,
        "The 1st lvl1 section should have (a title and) a single lvl2 section as child: {lvl1_a:?}"
    );
    //TODO: test title lvl1a[0]
    let lvl2 = ssubel_to_section(&lvl1_a[1]).children();
    assert_eq!(
        lvl2.len(),
        2,
        "The lvl2 section should have (a title and) a single lvl3 section as child: {lvl2:?}"
    );
    //TODO: test title lvl2[0]
    let lvl3_a = ssubel_to_section(&lvl2[1]).children();
    assert_eq!(
        lvl3_a.len(),
        1,
        "The 1st lvl3 section should just a title: {lvl3_a:?}"
    );
    //TODO: test title lvl3a[0]

    let lvl1_b = ssubel_to_section(&lvl0[2]).children();
    assert_eq!(
        lvl1_b.len(),
        2,
        "The 2nd lvl1 section should have (a title and) a single lvl2 section as child: {lvl1_b:?}"
    );
    //TODO: test title lvl1b[0]
    let lvl3_b = ssubel_to_section(&lvl1_b[1]).children();
    assert_eq!(
        lvl3_b.len(),
        1,
        "The 2nd lvl3 section should have just a title: {lvl3_b:?}"
    );
    //TODO: test title lvl3b[0]
}

#[test]
fn test_convert_image_options() {
    let doctree = parse(
        ".. image:: /path/to/img.jpg\n   :scale: 90%\n   :alt: some alt  \n   :align: left\n\n",
    )
    .unwrap();
    let lvl0 = doctree.children();
    assert_eq!(lvl0.len(), 1, "Should be a single image: {lvl0:?}");
    let be = ssubel_to_body_element(&lvl0[0]);
    let img = body_element_to_image(be);
    assert_eq!(img.extra().scale, Some(90));
    assert_eq!(img.extra().alt.as_deref(), Some("some alt"));
    assert_eq!(img.extra().align, Some("left".parse().unwrap()));
    assert_eq!(img.extra().uri, "/path/to/img.jpg".parse().unwrap());
}

#[test]
fn convert_directive_names_any_case() {
    let doctree = parse(
        "\
.. NOTE:: Upper case.

.. Warning::

   Mixed case.

.. EPIGRAPH::

   Upper case.

.. CODE:: python

   x = 1

.. Code-Block:: python

   y = 2

.. RAW:: html

   <hr>
",
    )
    .unwrap();
    let lvl0 = doctree.children();
    assert_eq!(lvl0.len(), 6, "Should be six directives: {lvl0:?}");
    let be: Vec<_> = lvl0.iter().map(ssubel_to_body_element).collect();
    assert!(matches!(be[0], c::BodyElement::Note(_)), "{:?}", be[0]);
    assert!(matches!(be[1], c::BodyElement::Warning(_)), "{:?}", be[1]);
    let c::BodyElement::BlockQuote(bq) = be[2] else {
        panic!("Expected BlockQuote, not {:?}", be[2]);
    };
    assert_eq!(bq.classes(), &["epigraph"]);
    let c::BodyElement::LiteralBlock(code) = be[3] else {
        panic!("Expected LiteralBlock, not {:?}", be[3]);
    };
    assert_eq!(code.classes(), &["code", "python"]);
    let c::BodyElement::LiteralBlock(code) = be[4] else {
        panic!("Expected LiteralBlock, not {:?}", be[4]);
    };
    assert_eq!(code.classes(), &["code", "python"]);
    assert!(matches!(be[5], c::BodyElement::Raw(_)), "{:?}", be[5]);
}

fn attribution(rst: &str) -> e::Attribution {
    let doctree = parse(rst).unwrap();
    let be = ssubel_to_body_element(doctree.children().last().unwrap());
    let c::BodyElement::BlockQuote(bq) = be else {
        panic!("Expected BlockQuote, not {be:?}");
    };
    let [
        c::SubBlockQuote::BodyElement(_),
        c::SubBlockQuote::Attribution(a),
    ] = &bq.children()[..]
    else {
        panic!("Expected a paragraph and an attribution, not {bq:?}");
    };
    *a.clone()
}

#[test]
fn convert_attribution() {
    // no final newline
    for dash in ["--", "---", "\u{2014}", "-- "] {
        let a = attribution(&format!("Para.\n\n   Quoted text.\n\n   {dash}Name"));
        assert_eq!(a.children(), &["Name".into()], "{dash:?}");
    }
    for typ in ["epigraph", "highlights", "pull-quote"] {
        for quote in ["\n\n   Quoted text.", " Quoted\n   text."] {
            let a = attribution(&format!(".. {typ}::{quote}\n\n   -- Name\n"));
            assert_eq!(a.children(), &["Name".into()], "{typ} {quote:?}");
        }
    }
}

#[test]
fn convert_attribution_multiline() {
    for indent in ["   ", "      "] {
        let a = attribution(&format!(
            "Para.\n\n   Quoted text.\n\n   -- *Name*,\n{indent}Some *Book*\n"
        ));
        let expected: Vec<c::TextOrInlineElement> = vec![
            e::Emphasis::with_children(vec!["Name".into()]).into(),
            ",".into(),
            " ".into(),
            "Some ".into(),
            e::Emphasis::with_children(vec!["Book".into()]).into(),
        ];
        assert_eq!(a.children(), &expected, "{indent:?}");
    }
}
