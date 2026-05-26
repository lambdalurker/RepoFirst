# Repofirst code documentation

This document describes the internal structure of the Repofirst CLI and how the main modules cooperate to build a repository summary.

## High-level flow

1. CLI arguments are parsed in `main.rs` using `clap`.
2. The selected command calls a small set of detection utilities in `core/*`.
3. Results are packed into a `RepoInfo` model.
4. Output is formatted and printed in `ui/*`.

## Module map

### Entry point

- `src/main.rs`
  - Defines CLI commands and flags.
  - Orchestrates the summary pipeline.
  - Prints results for each subcommand.

### Models

- `src/models/repo.rs`
  - `RepoInfo` is the aggregate model used by `summary`.
  - `DirectoryInfo`, `GitInfo`, `SummaryStats` are simple DTOs.

### Core detection

- `src/core/architecture.rs`
  - `detect_architecture` inspects `Cargo.toml` and project layout.
  - Returns an `Architecture` with `kind` and `reasons`.

- `src/core/detector.rs`
  - `detect_entry_points` checks known entry point filenames.
  - Java detection scans `src/main/java` and searches for `main` methods.
  - `detect_important_files` checks for docs, build, CI, and config files.

- `src/core/intelligence.rs`
  - `detect_features` reads dependencies from `Cargo.toml` and tags features.
  - Adds generic flags like `Testing` or `Containerized` when found.

- `src/core/language.rs`
  - `detect_language` scores languages using file indicators and extensions.
  - Highest scoring language is returned.

- `src/core/scanner.rs`
  - `scan_directories` walks the repository, skipping `.git`, `target`, `node_modules`.
  - Returns directories sorted by file count.

- `src/core/suggester.rs`
  - `suggest_files` returns a prioritized list of files to read first.

### Git

- `src/git.rs`
  - `get_git_info` shells out to git to retrieve branch, last commit, and contributors.
  - Returns `None` if not a git repo or if git cannot be queried.

### Statistics

- `src/stats.rs`
  - `get_stats` counts files, directories, total lines, and non-empty lines.
  - Determines the largest directory by entry count.

### UI

- `src/ui/formatter.rs`
  - `print_summary` formats the full summary with colored sections.
  - Uses `colored` for styling.

- `src/ui/ui.rs`
  - `loading` provides a spinner for long scans using `indicatif`.

- `src/ui/welcome.rs`
  - `show_welcome` prints the banner and quick start when no command is passed.

## Summary pipeline details

When running `repofirst summary [path]`:

1. `detect_architecture` determines architecture hints and reasons.
2. `get_stats` computes repository statistics.
3. `RepoInfo` is built using:
   - `detect_language`
   - `detect_entry_points`
   - `detect_important_files`
   - `scan_directories`
   - `get_git_info`
   - `detect_features`
   - `suggest_files`
4. `print_summary` renders the data to the terminal.

## Error handling

- File reads generally fall back to empty content and continue.
- Git commands return `None` if the repo is not available.
- Walkers skip invalid entries rather than failing the whole scan.

## Extending Repofirst

Common extension points:

- Add new entry point patterns in `core/detector.rs`.
- Add feature checks in `core/intelligence.rs`.
- Add new architecture patterns in `core/architecture.rs`.
- Expand the UI in `ui/formatter.rs`.
