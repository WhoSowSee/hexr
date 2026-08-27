# Changelog

## [1.4.0] - 2026-08-27

### Features

- Added: `q` shortcut for quitting in the standard keymap

### Bug Fixes

- Fixed: help output indentation and spacing in the options section

### Refactoring

- Refactored: core modules to remove dead code and split oversized files

### Packaging

- Added: Nix flake outputs for building, running, installing, and development
- Migrated: Snap package from `core22` to `core24` with native AMD64 and ARM64 builds
- Updated: GitHub Actions and release validation

### Maintenance

- Updated: crate version to `1.4.0`
- Updated: compatible locked Rust dependencies
- Reduced: enabled `crossterm` features to the required event and Windows support

### Documentation

- Added: Nix installation instructions to the English and Russian READMEs

## [1.3.0] - 2026-06-27

### Maintenance

- Updated: crate version to `1.3.0`
- Added: crates.io package metadata for README, repository, homepage, keywords, and categories
- Changed: minimum supported Rust version to `1.95.0`

### Documentation

- Updated: README badges for GitHub and crates.io

## [1.2.0] - 2026-03-01

### Features

- Added: selectable `pretty` and `simple` view styles
- Added: `:x` alias for save and quit
- Added: scrollable shortcuts popup
- Added: Russian README

### Bug Fixes

- Fixed: right frame border keeps theme color
- Fixed: empty-buffer insert mode behavior
- Fixed: input tests avoid field reassignment after `Default`

### Refactoring

- Refactored: legacy CLI flag aliases and help text
- Refactored: standard and Vim key bindings into explicit paths
- Refactored: tests into integration test files

### Maintenance

- Updated: `crossterm` to `0.29`
- Updated: README files and logo

## [1.1.0] - 2026-02-24

### Features

- Added: theme support
- Added: framed hex table UI with dynamic status prompt
- Added: Save As flow for unsaved buffers

### Maintenance

- Added: LICENSE
- Updated: `.gitignore`
- Updated: package version to `1.1.0`

## [0.1.0] - 2026-02-23

### Added

- Initial terminal hex editor implementation
