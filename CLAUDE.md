# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project

workline is the user's work-item list for Claude Code sessions, kept outside their repositories and shared across projects. It has four parts:
- `workline`: a single-file Python CLI.
- `skill/SKILL.md`: the skill that tells Claude when and how to use the CLI.
- A user-level `SessionStart` hook that injects a summary of the current project's list.
- `viewer/`: a read-only GUI in Rust, on the user's toolkit frit.

README.md describes the data layout and the request model.

The installed pieces are links into this directory, so edits take effect immediately everywhere:
- `~/.local/bin/workline` points to `./workline`.
- `~/.claude/skills/workline` points to `./skill`.
- The hook in `~/.claude/settings.json` runs `~/.local/bin/workline hook session-start 2>/dev/null || true`.

The viewer is the exception: `cargo install` copies its binary (README.md, Viewer), so the user reinstalls it after changes. `viewer/workline-viewer.desktop` is named after the window's app ID in `main.rs`; keep them the same.

## Testing

The Python CLI has no test suite or build step. Test it by hand against a scratch store, never the real one in `~/.local/share/workline`, which holds the user's actual items:

```sh
export WORKLINE_DIR=/tmp/<scratch>/store     # every command then uses this store
workline -p game add todo "Title" -m "body"  # -p goes before the command
echo '{"cwd":"/path/to/a/project"}' | workline hook session-start   # what a session would see
python3 -c 'import json, os; json.load(open(os.path.expanduser("~/.claude/settings.json")))'     # after touching the hook
```

Project resolution reads the real config (`~/.config/workline/config.toml`) even with `WORKLINE_DIR` set. Use `WORKLINE_PROJECT` or `-p` to test without depending on it, and set `XDG_CONFIG_HOME` to a scratch directory before testing `workline projects add`, which writes to it.

For the viewer, in `viewer/`:

```sh
cargo +nightly fmt                           # nightly: rustfmt.toml uses unstable options
cargo clippy --all-targets -- -D warnings
cargo test                                   # reading the store
WORKLINE_DIR=/tmp/<scratch>/store cargo run
```

To check it with real input and screenshots, run it in a headless sway with the scripts in `tools/headless` of [frit's repository](https://github.com/plish-plash/frit) (see the README.md there).

## Architecture

- **Storage:** one Markdown file per item, `items/<project>/<project>-<n>.md`, with a hand-parsed `key: value` front matter. List fields (`unblocks`, `blocked_by`) are comma-separated, and `FIELDS` sets the order fields are written in.
  - Ids are allocated as max+1, and the file is created with `O_EXCL`. Several sessions (worktrees) may add items at the same moment, so keep that.
  - Item bodies are free Markdown that users and Claude edit directly (`workline path ID`). Status changes go through the CLI and append dated `## <Heading> (<date>)` sections.
  - `resolution()` finds the closing section by its heading (`## Resolution`, `## Dropped`, `## Promoted`). Renaming those headings breaks what dependents see.
- **Project resolution (`resolve_project`):** `WORKLINE_PROJECT`, then the git common dir's parent matched against configured paths (so worktrees resolve to their main checkout), then the `origin` remote, then the deepest configured path containing the directory, then the repository's folder name. The hook resolves from the `cwd` in its stdin JSON, not the process's directory.
- **Config:** `workline projects add` appends to the config as text, since the standard library can't write TOML and the user's comments must survive. It parses the result before writing it. Changing or removing a project is still done by hand.
- **Requests:** `workline request DEP` creates two items:
  - the need, in the dependency, with `from:` and `unblocks:`;
  - the follow-up, in the requester, with `blocked_by:`.

  Closing an item that has `unblocks` requires `-m`, because that text is what the dependent's session reads in `workline show`. "Waiting" and "unblocked" aren't stored: they're computed from the blockers' statuses.
- **Summary:** `summary()` produces the hook's text, which goes straight into a session's context, so keep it short. It prints nothing for a directory that is neither configured nor has items. The hook must never fail or slow session start: stdlib only, and no network.
- **Viewer (`viewer/`):** `store.rs` reads the item files itself rather than through the CLI, so it repeats `parse()`, `is_waiting()`, `resolution()` and the data directory's rules: change both when the format or those rules change. It doesn't read the config, so it lists only projects that have items. `main.rs` is the window, built with `frit` on `frit-wayland` on Linux and `frit-winit` elsewhere; both have the same `run`, so only the `use` differs. The details pane is the outer splitter's, around the projects and the table, so that it spans the window when it is at the bottom; it is hidden while no item is selected. The frit crates come from crates.io, and nothing here may need a checkout of frit; read [its DESIGN.md](https://github.com/plish-plash/frit/blob/main/DESIGN.md) before changing the interface. When frit lacks something, file it with `workline request frit`.

## Constraints

- The CLI is Python 3.11+ standard library only (`tomllib`). No dependencies, no packaging.
- The viewer is read-only. Refresh reads the store again; nothing watches the filesystem.
- The skill must stay project-neutral: don't name the user's projects in it, and keep its examples general.
- Projects using workline get no help from their own CLAUDE.md. The skill and the hook summary must be enough for Claude to follow the workflow without being told, so fix gaps in behaviour there.
- The skill's rules that the user chose:
  - requests explain the need and why, never a proposed API;
  - each request carries a resume plan (`--then`);
  - the kinds are idea / todo / design;
  - work that belongs to the current change is fixed, not filed.
- The CLI's printed hints (summary, errors) name commands, so keep them in sync with the skill when renaming or changing commands.
