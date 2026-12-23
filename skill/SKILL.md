---
name: workline
description: The user's work-item list, kept outside the repositories with the `workline` command and shared across projects. Use it when work comes up that falls outside this session's task: an idea worth considering later, a problem found outside the current change, a change that needs its own design, or a feature missing from a project this one depends on, which must be requested instead of worked around. Also use it when a session starts with a workline summary listing requests from dependents or unblocked items, when the user asks what's left to do, and when finishing work that resolves an item.
---

# Workline

`workline` keeps the user's work items outside the repositories, one Markdown file per item, so nothing is committed and every project's list is visible from any project. A session starts with a short summary of the current project's list when there is anything to show. Run `workline -h` (and `workline <command> -h`) for the details.

## What to file, and what to just do

The list is for work this session isn't going to do. It isn't a place to put work off. If something small turns up along the way and fixing it belongs with the current change, fix it and mention it in your summary as usual. Examples: a bug in code you're already changing, a stale comment beside it, a missing test for the behaviour you're touching.

File an item only when one of these applies:
- the work is outside the current task, and doing it would widen the change beyond what the user asked for;
- it needs a decision or a design discussion that the user hasn't had;
- the user chose to leave it for later.

When you file something, tell the user in one line, for example "Filed api-14 (todo): …". Choose the kind by how much thought the work needs, not by how important it is:

- **idea**: worth considering, and may never happen. Examples: an alternative raised during design discussion, an "it might be nice if…", a question to revisit.
- **todo**: a single piece of work, clear enough to do in one sitting without design discussion, that belongs to another task. Examples: a bug noticed in a module you aren't working on, an inaccurate doc elsewhere, a cleanup that would clutter the current diff.
- **design**: needs design consideration or a large change before code is written.

```sh
workline add todo "Config loader ignores XDG_CONFIG_DIRS" -m "config.rs, load(): reads only XDG_CONFIG_HOME, so system-wide defaults are never found. Noticed while ..."
workline add design "Undo across multiple documents" -m - <<'EOF'
What came up, why it matters, and what the discussion had settled or ruled out so far.
EOF
```

The title is one line. The body should let a later session with no memory of this one pick the item up: where in the code, what was observed, what was already decided or ruled out. Before adding, check `workline list` and the project's roadmap, and add a note to an existing item (`workline note`) rather than duplicating it.

An item that becomes a roadmap entry is closed with `workline promote ID -m "ROADMAP.md, <section>"`. Ideas the user rejects are closed with `workline drop`.

## When a dependency is missing something

A project can depend on others in the user's config (`workline projects` shows which), and the session summary names them. When a dependency lacks a feature, don't build a workaround in the dependent, and don't change the dependency's repository. Leave the feature unfinished and file a request:

```sh
workline request engine "Loading assets without blocking the frame" \
  --need "$(cat <<'EOF'
What the dependent is trying to do, why, and what users see without it ...
EOF
)" \
  --then "$(cat <<'EOF'
What to do here once the dependency has it ...
EOF
)"
```

This creates two linked items: the need in the dependency's list, and a follow-up in this project's list. The follow-up waits until the need is closed, and the command prints both ids.

**The need explains; it doesn't design.** Describe:
- what the dependent is trying to do, and for whom;
- why the dependency's current API doesn't allow it (what you tried, and what's missing or wrong);
- what behaviour is needed, and which cases matter;
- what stays unfinished in the meantime.

Don't propose an API, type names or an implementation. The session in the dependency has the context on its own design practices and decides how to provide it. Title the need as a capability ("Loading assets without blocking the frame"), not as a function ("Add an async load_texture"). `--kind` is the requester's guess at its size, and the dependency's session can change it.

**The follow-up (`--then`) is the plan for resuming.** A later session in this project will read it with no memory of this one, so make it complete:
- which files and functions are affected;
- what the code does now, and what it should do once the need is met;
- any partial work, and the user-visible behaviour to check.

Also leave a `TODO(<follow-up id>)` comment at each affected place in the code, plus whatever the project's CLAUDE.md asks for, such as roadmap notes.

## Requests from dependents

A summary that lists "Requests from dependents" means another project needs something from this one. They have the same standing as this project's own items: they're filed for the user to pick up, not for you to start unprompted. When working on one:
- decide the design here, following this project's own docs and conventions;
- read the dependent's code if it helps you understand the need, but don't change it.

Retriage with `workline set ID --kind design` if the requester's guess was wrong. If the request isn't the right fit for this project, discuss it with the user, then close it with `workline drop ID -m "why, and what the dependent could do instead"`.

When it's done, close it with a resolution the dependent's session can act on, naming the API it gets and how to use it:

```sh
workline done engine-14 -m "AssetServer::load returns a handle at once and fills it on a worker thread; see the streaming example."
```

`workline` refuses to close a request without `-m`, because the dependent's follow-up shows this text.

## Unblocked items

A summary that lists "Unblocked, ready to resume" items means a dependency has closed what they were waiting on. `workline show ID` prints:
- the item's plan for resuming;
- the blocker's resolution: what the dependency delivered, or why it was dropped.

If the delivered API differs from what the plan assumed, adapt the plan. Then remove the `TODO(<id>)` comments and close the item with `workline done ID`.

## Other commands

```sh
workline list [-a] [-k KIND] [-s open|closed|all] [-r] [-w]   # -a every project, -r requests, -w waiting
workline show ID...            # the item, plus its blockers' resolutions
workline note ID "text"        # append a dated note
workline set ID --kind K --title T --blocked-by ID,ID
workline path ID               # the item's file: edit the body there; change status only through workline
workline done|drop|promote ID -m "..."
workline reopen ID
workline -p NAME list          # another project's list (-p goes before the command)
workline projects              # the user's projects, and what each depends on
workline projects add [PATH] [--name NAME] [--depends-on NAME,NAME]   # default: the current repository
```

Add a project only when the user asks for it or agrees to it. Its dependencies must be added first. To change or remove one, edit the config file, `~/.config/workline/config.toml`.
