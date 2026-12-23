# workline

A work-item list that Claude Code sessions keep for you, shared across all your projects.

Work on one thing always turns up others: a bug in another module, an idea for later, a feature missing from a library you also maintain. With workline, Claude files them as it goes and stays on the task you gave it. Each item has enough context for a later session to pick it up cold.

It is most useful when your projects depend on each other. When Claude finds that a dependency lacks something, it doesn't build a workaround. It files a request in the dependency's list, explaining the need, and a plan for resuming in the current project's. Sessions in the dependency see the request when they start. Once it's done, the next session in the project that asked is told that its work is unblocked, and the item has the plan along with what was delivered.

- **Nothing to repeat:** every session starts with a short summary of its project's list, and a skill teaches Claude the workflow, so your projects' `CLAUDE.md` files don't have to mention it.
- **No clutter in your repositories:** items are plain Markdown files in your home directory, which you can read and edit yourself. The most that goes in your code is a `TODO` naming the item it waits for.
- **Nothing to run:** it is a single Python script, with no server, account or dependencies. An optional [viewer](#viewer) shows every project's items in a window.

## What's in it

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

3. Add your projects, each after the projects it depends on:

   ```sh
   workline projects add ~/src/engine
   workline projects add ~/src/game --depends-on engine
   ```

   Without a path, it adds the repository you are in. The project is named after its folder unless you pass `--name`. To change or remove a project, edit `~/.config/workline/config.toml`, where they are kept:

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

It is written in Rust (1.96 or later) with [frit](https://github.com/plish-plash/frit), which cargo downloads from crates.io. From the top of the checkout:

```sh
cd viewer && cargo run --release
```

To install it as an app on Linux, from the top of the checkout:

```sh
cargo install --path viewer --locked --root ~/.local
cp viewer/workline-viewer.desktop ~/.local/share/applications/
```

The first command puts the program in `~/.local/bin`, which must be in the desktop session's `PATH`. Run it again to update the app after changes to the viewer. To remove it, run `cargo uninstall --root ~/.local workline-viewer` and delete the copied file.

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
