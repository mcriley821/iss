# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```sh
cargo build           # compile
cargo build --release # optimized binary → target/release/iss
cargo test            # all tests
cargo test store      # single module
cargo run -- <cmd>    # run without install
```

Install locally:
```sh
cargo install --path .
```

## Architecture

Single-binary Rust CLI. Data lives in `.tasks.json` at the git root — `store::find_root()` walks `cwd` ancestors looking for a `.git` directory, so `iss` works from any subdirectory.

**Data flow:** `main.rs` parses args via `clap` derive macros → dispatches to `commands/<cmd>.rs` → each command calls `store::load()`, mutates `TaskStore`, calls `store::save()`. Save is atomic: write to `.tasks.json.tmp`, then `rename`.

**Key modules:**
- `models.rs` — `Issue`, `Comment`, `Status`, `TaskStore`; `TaskStore` owns `next_issue_id()` and `find_issue[_mut]()` helpers
- `store.rs` — load/save `.tasks.json`; tests use `tempfile::TempDir` + `set_current_dir` to fake a git root
- `search.rs` — case-insensitive full-text match across title, description, comments, tags
- `display.rs` — ANSI output via `colored`; `highlight_match` bolds/yellows the query fragment in search results
- `commands/edit.rs` — when called with no `--title`/`--desc` flags, serializes issue to JSON, opens `$EDITOR`/`$VISUAL`/`vi`, reads back and parses

## .tasks.json schema

```json
{
  "version": "1",
  "issues": [
    {
      "id": 1,
      "title": "...",
      "description": "...",
      "tags": ["bug"],
      "status": "open",
      "created_at": "2026-05-09T12:00:00Z",
      "comments": [{ "id": 1, "body": "...", "created_at": "..." }]
    }
  ]
}
```

`status` serializes as `"open"` / `"closed"` (lowercase via `#[serde(rename_all = "lowercase")]`).

## Testing conventions

Store tests call `std::env::set_current_dir(tmpdir.path())` to redirect `find_root()` — tests are **not** isolated from each other if run in the same thread with conflicting `cwd` changes. Run `cargo test -- --test-threads=1` if you see flaky store tests.
