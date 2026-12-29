use derive_builder::Builder;

/// Render options for the `render_*` functions.
#[derive(Builder, Debug, Default, PartialEq, Eq, Hash, Clone)]
#[builder(derive(Debug, PartialEq, Eq, Hash))]
#[builder(build_fn(private, name = "fallible_build"))]
#[builder_struct_attr(doc = r"Builder for [`RenderOptions`].

# Examples

```
use rst_renderer::RenderOptionsBuilder;

let opts = RenderOptionsBuilder::default()
    .standalone(true)
    .build();
```")]
pub struct RenderOptions {
    /// The initial header level.
    /// Currently only respected for HTML output using [`render_html`](crate::render_html).
    #[builder(default = 0)]
    pub initial_header_level: u8,
    /// Produce a standalone document.
    #[builder(default = true)]
    pub standalone: bool,
    /// Indent output.
    #[builder(default = false)]
    pub pretty: bool,
}

impl RenderOptionsBuilder {
    #[expect(clippy::missing_panics_doc)]
    pub fn build(&mut self) -> RenderOptions {
        self.fallible_build()
            .expect("All required fields set at initialization")
    }
}

impl From<bool> for RenderOptions {
    fn from(standalone: bool) -> Self {
        RenderOptionsBuilder::default()
            .standalone(standalone)
            .build()
    }
}

#[cfg(test)]
mod tests {
    use super::RenderOptionsBuilder;

    #[test]
    fn no_required_fields_added_to_render_options() {
        RenderOptionsBuilder::default().build();
    }
}
