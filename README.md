# Repofirst

Repofirst is a small CLI that helps you understand an unfamiliar repository quickly. It scans a project path, detects language and architecture hints, highlights entry points and important files, and summarizes basic stats.

## Features

- Detects primary language by file indicators and extensions
- Lists entry points and important files
- Scans and ranks directories by file count
- Extracts basic git info (branch, last commit, contributors)
- Suggests key files to read first
- Summarizes repository stats and architecture hints

## Installation

Build from source with Cargo:

```bash
cargo build --release
```

The binary will be at `target/release/Repofirst`.

## Quick start

Run against the current folder:

```bash
repofirst summary .
```

Other examples:

```bash
repofirst architecture .
repofirst stats .
repofirst git .
repofirst suggest .
```

## Commands

- `summary [path]` - full repository overview
- `scan [path]` - list directories (top 10 by file count)
- `features [path]` - detect project features
- `git [path]` - show git information
- `suggest [path]` - suggest key files to read
- `entrypoints [path]` - show entry files
- `stats [path]` - repository statistics
- `architecture [path]` - guess architecture
- `version` - show the CLI version

## How it works

Repofirst uses a mix of heuristics:

- `core/language.rs` scores languages from known project files and file extensions.
- `core/detector.rs` finds entry points and important files.
- `core/architecture.rs` checks for common crate patterns and frameworks.
- `core/scanner.rs` walks directories and counts files.
- `core/intelligence.rs` detects features from dependencies and project layout.
- `core/suggester.rs` prioritizes files to read first.
- `git.rs` shells out to git for basic repository info.
- `stats.rs` counts files, directories, and lines.

## Notes

- The directory scan skips `target`, `node_modules`, and `.git`.
- Git info is only available when the path is a git repository.

## License

Not specified.
