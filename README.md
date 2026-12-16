# workline

A work-item list for Claude Code sessions, kept outside the repositories and shared across projects.

- `workline`: the command (Python 3.11+, no dependencies), linked from `~/.local/bin/workline`.
- `skill/SKILL.md`: tells Claude when and how to file items. Linked from `~/.claude/skills/workline`.
- A `SessionStart` hook in `~/.claude/settings.json` runs `workline hook session-start`. It gives each session a summary of its project's list: counts, requests from dependents, and items that a dependency has unblocked.
- `viewer/`: a window that shows every project's items (see below).

## Setup

You need [Claude Code](https://claude.com/claude-code), git and Python 3.11 or later. The steps are for Linux and macOS. The links point into the checkout, so clone it somewhere it can stay.

1. Clone the repository, and link the command and the skill:

   ```sh
   git clone https://github.com/plish-plash/workline.git
   cd workline
   mkdir -p ~/.local/bin ~/.claude/skills
   ln -s "$PWD/workline" ~/.local/bin/workline
   ln -s "$PWD/skill" ~/.claude/skills/workline
   ```

   `~/.local/bin` must be in your `PATH`, so that Claude can run `workline`.

2. Add the hook to `~/.claude/settings.json`. If the file already has settings, merge this into them:

   ```json
   {
     "hooks": {
       "SessionStart": [
         {
           "hooks": [
             {
               "type": "command",
               "command": "\"$HOME/.local/bin/workline\" hook session-start 2>/dev/null || true",
               "timeout": 10
             }
           ]
         }
       ]
     }
   }
   ```

3. List your projects in `~/.config/workline/config.toml`, with the projects each one depends on:

   ```toml
   [projects.engine]
   path = "~/src/engine"

   [projects.game]
   path = "~/src/game"
   depends_on = ["engine"]
   ```

   A git repository that isn't listed can still have items, under its folder's name. Only listed projects can be sent requests.

4. Check it from one of the projects. The first command marks the current project with `*`, and the second prints what a new session there is told:

   ```sh
   workline projects
   workline summary
   ```

New Claude Code sessions now start with the summary. There is nothing to add to the projects themselves.

To move to another computer, also copy the items (`~/.local/share/workline`) and the config, and correct the paths in it. To update, run `git pull`.

## Viewer

The viewer is optional. The projects are on the left, the items of the one selected in the middle, and the details of the item selected on the right, or along the bottom of a tall window, until they are closed (Escape). It only reads the items: Refresh (F5) reads them again, and changes are made with `workline`. It runs on Wayland on Linux, and through winit elsewhere, which hasn't been tried yet.

It is written in Rust (1.96 or later) with [silica](https://github.com/plish-plash/silica), which must be checked out beside this repository. From the top of the checkout:

```sh
git clone https://github.com/plish-plash/silica.git ../silica
cd viewer && cargo run --release
```

To install it as an app on Linux, from the top of the checkout:

```sh
cargo install --path viewer --locked --root ~/.local
cp viewer/workline-viewer.desktop ~/.local/share/applications/
```

The first command puts the program in `~/.local/bin`, which must be in the desktop session's `PATH`. Run it again to update the app after changes to the viewer or to silica. To remove it, run `cargo uninstall --root ~/.local workline-viewer` and delete the copied file.

## Data

- Items: `$WORKLINE_DIR`, default `~/.local/share/workline/items/<project>/<id>.md`, one Markdown file per item with front matter.
- Projects: `~/.config/workline/config.toml` (see Setup).

The current project is found from the git repository's main checkout (so worktrees count as their repository), then from the `origin` remote, then from the configured path that contains the directory. Set `WORKLINE_PROJECT`, or pass `-p NAME` before the command, to override it.

## Kinds and statuses

- Kinds: `idea` (may never happen), `todo` (one sitting, no design needed), `design` (needs design or a large change).
- Statuses: `open`, `done`, `dropped`, `promoted` (moved to the project's roadmap).

## Requests between projects

`workline request DEP TITLE --need ... --then ...` creates two linked items:
- In the dependency, the need: what is needed and why, with no proposed API. The dependency's session designs it.
- In the requesting project, the plan for resuming once the need is met. It is blocked by the need.

Closing a request requires a resolution message (`workline done ID -m ...`). The dependent's summary then lists its follow-up as ready to resume, and `workline show` prints the resolution beside the plan.

## License

[MIT](LICENSE)
