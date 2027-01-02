# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.6.1](https://github.com/flying-sheep/rust-rst/compare/rst_renderer-v0.6.0...rst_renderer-v0.6.1) - 2027-01-02

### Added

- add admonition titles ([#116](https://github.com/flying-sheep/rust-rst/pull/116))

### Other

- crate subdirectory ([#114](https://github.com/flying-sheep/rust-rst/pull/114))

## [0.6.0](https://github.com/flying-sheep/rust-rst/compare/rst_renderer-v0.5.1...rst_renderer-v0.6.0) - 2027-01-01

### Added

- add rendering options to CLI (+`pretty` option) ([#96](https://github.com/flying-sheep/rust-rst/pull/96))
- render options ([#24](https://github.com/flying-sheep/rust-rst/pull/24))

### Fixed

- *(parser)* resolve named footnote references by name ([#103](https://github.com/flying-sheep/rust-rst/pull/103))
- *(parser)* match reference names regardless of case and whitespace ([#104](https://github.com/flying-sheep/rust-rst/pull/104))
- *(parser)* accept two underscores after an embedded URI ([#105](https://github.com/flying-sheep/rust-rst/pull/105))
- *(parser)* give each auto-numbered footnote its own number ([#102](https://github.com/flying-sheep/rust-rst/pull/102))
- keep joined: multiline admonition titles, list items, … ([#98](https://github.com/flying-sheep/rust-rst/pull/98))
- *(document_tree)* serialize text in inline elements ([#101](https://github.com/flying-sheep/rust-rst/pull/101))
- handle attributions in block quotes ([#106](https://github.com/flying-sheep/rust-rst/pull/106))
- respect `opts.standalone` for JSON rendering ([#95](https://github.com/flying-sheep/rust-rst/pull/95))
- *(parser)* convert generic admonitions with a title and body ([#92](https://github.com/flying-sheep/rust-rst/pull/92))

### Other

- update deps ([#88](https://github.com/flying-sheep/rust-rst/pull/88))

## [0.5.1](https://github.com/flying-sheep/rust-rst/compare/rst_renderer-v0.5.0...rst_renderer-v0.5.1) - 2026-12-23

### Other

- clean up ([#87](https://github.com/flying-sheep/rust-rst/pull/87))

## [0.5.0](https://github.com/flying-sheep/rust-rst/compare/rst_renderer-v0.4.2...rst_renderer-v0.5.0) - 2026-12-15

### Added

- Better HTML ([#69](https://github.com/flying-sheep/rust-rst/pull/69))
- `render_json_schema_document` to render the document tree’s JSON schema ([#72](https://github.com/flying-sheep/rust-rst/pull/72))

### Changed

- [**breaking**] Update to `document_tree` 0.5 ([#71](https://github.com/flying-sheep/rust-rst/pull/71))

### Fixed

- Render problematic nodes in HTML instead of panicking ([#79](https://github.com/flying-sheep/rust-rst/pull/79))

### Other

- fix tests for forks ([#82](https://github.com/flying-sheep/rust-rst/pull/82))

## [0.4.2](https://github.com/flying-sheep/rust-rst/compare/rst_renderer-v0.4.1...rst_renderer-v0.4.2) - 2025-04-13

### Other

- Footnote refs ([#67](https://github.com/flying-sheep/rust-rst/pull/67))
- Footnotes ([#65](https://github.com/flying-sheep/rust-rst/pull/65))
- clippy ([#66](https://github.com/flying-sheep/rust-rst/pull/66))
- bump edition again ([#64](https://github.com/flying-sheep/rust-rst/pull/64))
- Clippy ([#62](https://github.com/flying-sheep/rust-rst/pull/62))

## [0.4.1](https://github.com/flying-sheep/rust-rst/compare/rst_renderer-v0.4.0...rst_renderer-v0.4.1) - 2024-11-20

### Other

- Bump deps and refresh token ([#59](https://github.com/flying-sheep/rust-rst/pull/59))
- Bump serde-xml-rs to 0.5 ([#51](https://github.com/flying-sheep/rust-rst/pull/51))
- Migrate from quicli/failure to plain clap/anyhow ([#50](https://github.com/flying-sheep/rust-rst/pull/50))
- Format ([#38](https://github.com/flying-sheep/rust-rst/pull/38))
- Add CI ([#36](https://github.com/flying-sheep/rust-rst/pull/36))
