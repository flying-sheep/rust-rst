# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.6](https://github.com/flying-sheep/rust-rst/compare/rst-v0.4.5...rst-v0.4.6) - 2027-01-02

### Other

- updated the following local packages: rst_parser, rst_renderer

## [0.4.5](https://github.com/flying-sheep/rust-rst/compare/rst-v0.4.4...rst-v0.4.5) - 2027-01-01

### Added

- add rendering options to CLI (+`pretty` option) ([#96](https://github.com/flying-sheep/rust-rst/pull/96))
- render options ([#24](https://github.com/flying-sheep/rust-rst/pull/24))

### Fixed

- keep joined: multiline admonition titles, list items, … ([#98](https://github.com/flying-sheep/rust-rst/pull/98))

### Other

- update deps ([#88](https://github.com/flying-sheep/rust-rst/pull/88))

## [0.4.4](https://github.com/flying-sheep/rust-rst/compare/rst-v0.4.3...rst-v0.4.4) - 2026-12-23

### Other

- clean up ([#87](https://github.com/flying-sheep/rust-rst/pull/87))

## [0.4.3](https://github.com/flying-sheep/rust-rst/compare/rst-v0.4.2...rst-v0.4.3) - 2026-12-15

### Added

- `--schema` option to output the document tree’s JSON schema ([#72](https://github.com/flying-sheep/rust-rst/pull/72))

### Fixed

- substitution references that start or end at a line break ([#81](https://github.com/flying-sheep/rust-rst/pull/81))
- allow any indentation for directive content ([#80](https://github.com/flying-sheep/rust-rst/pull/80))
- Render problematic nodes in HTML instead of panicking ([#79](https://github.com/flying-sheep/rust-rst/pull/79))

### Other

- fix tests for forks ([#82](https://github.com/flying-sheep/rust-rst/pull/82))

## [0.4.2](https://github.com/flying-sheep/rust-rst/compare/rst-v0.4.1...rst-v0.4.2) - 2025-04-13

### Other

- clippy ([#66](https://github.com/flying-sheep/rust-rst/pull/66))
- bump edition again ([#64](https://github.com/flying-sheep/rust-rst/pull/64))
- Clippy ([#62](https://github.com/flying-sheep/rust-rst/pull/62))

## [0.4.1](https://github.com/flying-sheep/rust-rst/compare/rst-v0.4.0...rst-v0.4.1) - 2024-11-20

### Other

- Bump deps and refresh token ([#59](https://github.com/flying-sheep/rust-rst/pull/59))
- Migrate from quicli/failure to plain clap/anyhow ([#50](https://github.com/flying-sheep/rust-rst/pull/50))
- Clean up main ([#44](https://github.com/flying-sheep/rust-rst/pull/44))
- Allow reading from standard input ([#34](https://github.com/flying-sheep/rust-rst/pull/34))
- Trailing newlines ([#31](https://github.com/flying-sheep/rust-rst/pull/31))
- Format ([#38](https://github.com/flying-sheep/rust-rst/pull/38))
- Add CI ([#36](https://github.com/flying-sheep/rust-rst/pull/36))
