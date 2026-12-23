mod elems_cats;
mod multi;
#[cfg(test)]
pub mod tests;

use std::io::Write;

use anyhow::Result;

// use crate::url::Url;
use crate::opt::RenderOptions;
use document_tree::{Document, HasChildren};

/// Render document as HTML
///
/// # Errors
/// Returns error if serialization fails
pub fn render_html<W, O>(document: &Document, stream: W, opts: O) -> Result<()>
where
    W: Write,
    O: Into<RenderOptions>,
{
    let opts: RenderOptions = opts.into();
    let mut renderer = HTMLRenderer {
        stream,
        level: opts.initial_header_level,
    };
    if opts.standalone {
        document.render_html(&mut renderer)
    } else {
        document.children().render_html(&mut renderer)
    }
}

fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

struct HTMLRenderer<W>
where
    W: Write,
{
    stream: W,
    level: u8,
}

trait HTMLRender {
    fn render_html<W>(&self, renderer: &mut HTMLRenderer<W>) -> Result<()>
    where
        W: Write;
}

pub const FOOTNOTE_SYMBOLS: [char; 10] = ['*', '†', '‡', '§', '¶', '#', '♠', '♥', '♦', '♣'];

pub fn footnote_symbol(n: usize) -> String {
    FOOTNOTE_SYMBOLS
        .iter()
        .cycle()
        .nth(n - 1)
        .unwrap()
        .to_string()
}

const HEAD: &str = concat!(
    r#"<head>
<meta charset="utf-8">
<meta name="color-scheme" content="dark light">
<meta name="viewport" content="width=device-width, initial-scale=1">
<style>"#,
    include_str!("main.css"),
    "</style>\n</head>",
);

impl HTMLRender for Document {
    fn render_html<W>(&self, renderer: &mut HTMLRenderer<W>) -> Result<()>
    where
        W: Write,
    {
        writeln!(renderer.stream, "<!doctype html>\n<html>\n{HEAD}\n<body>")?;
        self.children().render_html(renderer)?;
        writeln!(renderer.stream, "</body>\n</html>")?;
        Ok(())
    }
}

//------------\\
//Things to do\\
//------------\\

//TODO: prettyprint option list
//TODO: render admonitions: Admonition, Attention, Hint, Note, Caution, Danger, Error, Important, Tip, Warning
//TODO: properly render tables

//TODO: add reference target: FootnoteReference, CitationReference, TitleReference
//TODO: add title: Abbr, Acronym
//TODO: convert math, set display attr
//TODO: add id: Rubric, Target, TargetInline
