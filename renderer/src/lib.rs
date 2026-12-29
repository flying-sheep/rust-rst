mod html;
mod opt;
#[cfg(test)]
mod tests;

use std::io::Write;

use anyhow::{Result, anyhow};
use document_tree::{Document, HasChildren};

pub use crate::html::render_html;
pub use opt::{RenderOptions, RenderOptionsBuilder};
pub use schemars::generate::SchemaSettings;

/// Render a document tree as JSON.
///
/// When [`RenderOptions::standalone`] is `false`, renders top-level children as JSONL.
///
/// # Errors
/// Returns an error if serialization fails.
pub fn render_json<W, O>(document: &Document, mut stream: W, opts: O) -> Result<()>
where
    W: Write,
    O: Into<RenderOptions>,
{
    let opts: RenderOptions = opts.into();
    if opts.standalone {
        serde_json::to_writer(stream, &document)?;
    } else {
        for child in document.children() {
            serde_json::to_writer(&mut stream, child)?;
            writeln!(stream)?;
        }
    }
    Ok(())
}

#[expect(clippy::missing_panics_doc, reason = "infallible")]
/// Render the JSON schema for [`document_tree::Document`].
pub fn render_json_schema_document<W>(stream: W, settings: SchemaSettings, pretty: bool)
where
    W: Write,
{
    let generator = settings.into_generator();
    let schema = generator.into_root_schema_for::<document_tree::Document>();
    let w = if pretty {
        serde_json::to_writer_pretty
    } else {
        serde_json::to_writer
    };
    w(stream, &schema).unwrap();
}

/// Render a document tree as XML.
///
/// Writes the document declaration if [`RenderOptions::standalone`] is `true`.
///
/// # Errors
/// Returns an error if serialization fails.
pub fn render_xml<W, O>(document: &Document, stream: W, opts: O) -> Result<()>
where
    W: Write,
    O: Into<RenderOptions>,
{
    let opts: RenderOptions = opts.into();
    serde_xml_rs::SerdeXml::new()
        .emitter(xml::writer::EmitterConfig::new().write_document_declaration(opts.standalone))
        .to_writer(stream, &document)
        .map_err(|e| anyhow!("Failed to serialize XML: {e}"))?;
    Ok(())
}
