# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.5.3](https://github.com/flying-sheep/rust-rst/compare/rst_parser-v0.5.2...rst_parser-v0.5.3) - 2027-01-02

### Fixed

- *(parser)* don’t start or end inline markup inside a word ([#117](https://github.com/flying-sheep/rust-rst/pull/117))

### Other

- crate subdirectory ([#114](https://github.com/flying-sheep/rust-rst/pull/114))

## [0.5.2](https://github.com/flying-sheep/rust-rst/compare/rst_parser-v0.5.1...rst_parser-v0.5.2) - 2027-01-01

### Fixed

- *(parser)* resolve named footnote references by name ([#103](https://github.com/flying-sheep/rust-rst/pull/103))
- *(parser)* match reference names regardless of case and whitespace ([#104](https://github.com/flying-sheep/rust-rst/pull/104))
- *(parser)* accept two underscores after an embedded URI ([#105](https://github.com/flying-sheep/rust-rst/pull/105))
- *(parser)* give each auto-numbered footnote its own number ([#102](https://github.com/flying-sheep/rust-rst/pull/102))
- keep joined: multiline admonition titles, list items, … ([#98](https://github.com/flying-sheep/rust-rst/pull/98))
- *(parser)* accept block quotes indented by 1 or 2 spaces ([#108](https://github.com/flying-sheep/rust-rst/pull/108))
- handle attributions in block quotes ([#106](https://github.com/flying-sheep/rust-rst/pull/106))
- *(parser)* convert generic admonitions with a title and body ([#92](https://github.com/flying-sheep/rust-rst/pull/92))
- accept directives and options case-insensitively ([#93](https://github.com/flying-sheep/rust-rst/pull/93))

### Other

- update deps ([#88](https://github.com/flying-sheep/rust-rst/pull/88))

## [0.5.1](https://github.com/flying-sheep/rust-rst/compare/rst_parser-v0.5.0...rst_parser-v0.5.1) - 2026-12-23

### Fixed

- error instead of panicking for nested title ([#85](https://github.com/flying-sheep/rust-rst/pull/85))

### Other

- clean up ([#87](https://github.com/flying-sheep/rust-rst/pull/87))

## [0.5.0](https://github.com/flying-sheep/rust-rst/compare/rst_parser-v0.4.2...rst_parser-v0.5.0) - 2026-12-15

### Changed

- [**breaking**] Update to `document_tree` 0.5 ([#71](https://github.com/flying-sheep/rust-rst/pull/71))

### Fixed

- substitution references that start or end at a line break ([#81](https://github.com/flying-sheep/rust-rst/pull/81))
- allow any indentation for directive content ([#80](https://github.com/flying-sheep/rust-rst/pull/80))

### Other

- Refactor standard transform ([#71](https://github.com/flying-sheep/rust-rst/pull/71))
- fix tests for forks ([#82](https://github.com/flying-sheep/rust-rst/pull/82))
- switch from pre-commit.ci to autofix.ci ([#75](https://github.com/flying-sheep/rust-rst/pull/75))
- [pre-commit.ci] pre-commit autoupdate ([#73](https://github.com/flying-sheep/rust-rst/pull/73))

## [0.4.2](https://github.com/flying-sheep/rust-rst/compare/rst_parser-v0.4.1...rst_parser-v0.4.2) - 2025-04-13

### Other

- Footnote refs ([#67](https://github.com/flying-sheep/rust-rst/pull/67))
- Visitor ([#68](https://github.com/flying-sheep/rust-rst/pull/68))
- Footnotes ([#65](https://github.com/flying-sheep/rust-rst/pull/65))
- clippy ([#66](https://github.com/flying-sheep/rust-rst/pull/66))
- Support block quote ([#61](https://github.com/flying-sheep/rust-rst/pull/61))
- bump edition again ([#64](https://github.com/flying-sheep/rust-rst/pull/64))
- Clippy ([#62](https://github.com/flying-sheep/rust-rst/pull/62))

## [0.4.1](https://github.com/flying-sheep/rust-rst/compare/rst_parser-v0.4.0...rst_parser-v0.4.1) - 2024-11-20

### Other

- Handle images with multiple options ([#53](https://github.com/flying-sheep/rust-rst/pull/53))
- Fix parsing of percentage in image scale attributes ([#54](https://github.com/flying-sheep/rust-rst/pull/54))
- Migrate from quicli/failure to plain clap/anyhow ([#50](https://github.com/flying-sheep/rust-rst/pull/50))
- Trailing newlines ([#31](https://github.com/flying-sheep/rust-rst/pull/31))
- Format ([#38](https://github.com/flying-sheep/rust-rst/pull/38))
- Add CI ([#36](https://github.com/flying-sheep/rust-rst/pull/36))
