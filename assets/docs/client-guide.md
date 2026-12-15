<p align="left">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../icone/mwp-art.png">
    <img src="../icone/mwp-art.png" alt="Module Work Plan" width="200">
  </picture>
</p>

# MWP Client Guide

How to use the `mwp` command-line client and the agent skills that come with it. For the ideas behind them, read the [philosophy](philosophy.md).

- [Install](#install)
- [Quick start](#quick-start)
- [Skills](#skills)
- [Commands](#commands)
- [A task from start to finish](#a-task-from-start-to-finish)
- [Common problems](#common-problems)

You usually talk to the agent, and the agent runs the commands. You can also run any of them yourself.

## Install

You need [Rust](https://rustup.rs) 1.95 or newer. From the root of this repository:

```sh
cd src/client/mwp
cargo build --release
```

The build creates three items in `src/client/mwp/target/release/`:

| Item | What it is |
|---|---|
| `mwp` (`mwp.exe` on Windows) | The client |
| `templates/` | The project template that `mwp init` copies |
| `skills/` | The agent skills that `mwp init` installs |

Add that folder to your `PATH`, or copy the three items together to a folder that is already there. **Keep them side by side:** `mwp init` does not work without the two folders. For the same reason, do not use `cargo install`, which copies only the executable.

Check the installation:

```sh
mwp --version
```

## Quick start

1. Open a terminal in your project's root folder and run:

   ```sh
   mwp init --name "My Store"
   ```

2. Open your AI agent in that folder and ask for the skill that fits your case:

   | Your case | Ask the agent |
   |---|---|
   | You only have an idea | "Use the mwp-new skill. I want to build an online store." |
   | The project already has code | "Use the mwp-adopt skill to document this project." |

3. When the first tasks exist, ask the agent to execute one: "Execute Task-261215-k7m3."

## Skills

Skills are instructions that teach an agent to work with MWP. `mwp init` installs all three in your project.

| Skill | Use it to | Result |
|---|---|---|
| `mwp` | Work day to day: create, execute, review and close tasks, or write modules, SPECs and ADRs | The change made, documented and closed with evidence |
| `mwp-new` | Turn an idea into a project, in a guided conversation | Project documents, modules and the first tasks, but no code |
| `mwp-adopt` | Document a project that already has code | Modules, SPECs and ADRs written from the code |

### How to call a skill

Ask in plain words and name the skill if you want to be sure: "Use the mwp skill to create a task for the checkout total." Many agents also choose the right skill by themselves from what you ask.

In Claude Code, you can type the skill's name as a command: `/mwp`, `/mwp-new` or `/mwp-adopt`.

### `mwp`: daily work

Examples of what to ask:

- "Create a task to apply a 10% discount at checkout."
- "Execute Task-261215-k7m3."
- "I checked the manual criteria of Task-261215-k7m3 and they are right. Close it."
- "Write an ADR about why we chose SQLite."

Some steps are yours, and the agent stops to wait for them:

- **Approving plans:** for size L and XL tasks, read the plan and set `plan_approved:` in the task.
- **Accepting decisions:** change an ADR's `status:` from `proposed` to `accepted`.
- **Verifying manual criteria:** confirm the `[manual]` criteria the agent cannot check by itself.

### `mwp-new`: from an idea to a project

The agent asks a few questions at a time, in six stages: the idea, the words, the rules, the modules, the technical choices and the first tasks. You do not need to know MWP or have every answer: "I don't know" is fine, and the agent suggests a simple choice.

It recaps each stage and writes the documents only after you confirm. You can stop at any time and ask to continue later.

### `mwp-adopt`: a project that already has code

Reading source code **can consume many tokens**. The agent first estimates the cost, offers a smaller scope and waits for your yes before it opens any source file.

It writes only in `mwp/` and never changes your code. It proposes the modules for your approval, documents them one at a time, and ends with a report of open questions and possible bugs.

### Where the skills are installed

| Agent | `--agent` value | Folder |
|---|---|---|
| Claude Code | `claude` | `.claude/skills/` |
| Codex | `codex` | `.agents/skills/` |
| Cursor | `cursor` | `.agents/skills/` |
| GitHub Copilot | `copilot` | `.agents/skills/` |
| Other agents that use `.agents/skills/` | `other` | `.agents/skills/` |

To update the skills of an existing project, copy the folders inside `skills/`, next to the executable, over the ones in the project. `mwp init` does not run twice in the same project.

## Commands

Run `mwp help`, or `mwp help <command>`, to see the options in the terminal. For the task commands, use `mwp help task <command>`.

All commands except `init` work from any subfolder of the project. A command that fails prints an error and exits with a non-zero code, so you can use it in scripts and CI.

| Command | What it does |
|---|---|
| [`mwp init`](#mwp-init) | Creates the MWP structure in the current folder |
| [`mwp next`](#mwp-next) | Generates an unused ID |
| [`mwp context`](#mwp-context) | Lists what to read for a task |
| [`mwp locks`](#mwp-locks) | Shows which tasks hold modules |
| [`mwp map`](#mwp-map) | Prints, updates or checks the module table |
| [`mwp lint`](#mwp-lint) | Checks the MWP documents |
| [`mwp task new`](#mwp-task-new) | Creates a task |
| [`mwp task start`](#mwp-task-start) | Starts or resumes a task |
| [`mwp task block`](#mwp-task-block) | Stops a task and frees its modules |
| [`mwp task review`](#mwp-task-review) | Waits for a person's verification |
| [`mwp task close`](#mwp-task-close) | Checks a task and closes it |

### `mwp init`

```sh
mwp init [--name <NAME>] [--agent <AGENT>]
```

Creates `AGENTS.md`, the `mwp/` folder and the skills in the **current folder**.

| Option | Meaning |
|---|---|
| `--name` | The project's name. Default: the folder's name |
| `--agent` | The agents that will use the project, separated by commas. Default: skills for all of them |

```sh
mwp init --name "My Store" --agent claude,codex
```

It never overwrites a file, and at the end it lists what is left to do. If the folder already has an `AGENTS.md`, `CLAUDE.md` or `GEMINI.md`, follow the instructions it prints, so your agent finds MWP.

### `mwp next`

```sh
mwp next <Task|SP|ADR|TEST>
```

Prints an unused ID, such as `ADR-261215-k7m3`. It does not reserve the ID, so create the document right away.

| Prefix | For |
|---|---|
| `Task` | Tasks; `mwp task new` already generates one |
| `SP` | SPECs, which hold exact details |
| `ADR` | Decisions |
| `TEST` | Automated tests |

### `mwp context`

```sh
mwp context <TASK ID> [--json]
```

Lists the documents needed for a task, in up to three groups: what to read, what to read if the task touches its subject, and what is missing. It prints the paths, not the content. Use `--json` for scripts.

### `mwp locks`

```sh
mwp locks [--json]
```

Shows each module held by a task in progress or in review. Two tasks cannot hold the same module at the same time.

Locks are seen only inside one copy of the project. If people work in different clones or worktrees, agree on who changes each module.

### `mwp map`

```sh
mwp map [--write | --check]
```

| Option | Meaning |
|---|---|
| none | Prints the module table |
| `--write` | Updates the table in `mwp/map.md` |
| `--check` | Fails if the table is out of date |

Run `mwp map --write` after you create a module or change its front matter (the fields at the top of the file). Do not edit the table by hand.

### `mwp lint`

```sh
mwp lint [--json]
```

Checks IDs, fields, references between documents, locks, closed tasks and the map. It changes nothing.

- **Errors** make the command fail. Fix them.
- **Warnings** do not. They show unfinished work, such as a `{{placeholder}}` still to fill in or a code path that does not exist yet.

### `mwp task new`

```sh
mwp task new <TITLE> --size <XS|S|M|L|XL>
```

Creates a task in `mwp/tasks/open/` and prints its path. The file still has `{{placeholders}}` to fill in: the goal, the modules and the acceptance criteria.

```sh
mwp task new "Checkout total" --size M
```

| Size | When |
|---|---|
| `XS` | A trivial change |
| `S` | A few lines in one module |
| `M` | A feature in one or two modules |
| `L` | Several modules; needs an approved plan |
| `XL` | Like L, with many manual criteria or a long verification |

### `mwp task start`

```sh
mwp task start <TASK ID>
```

Starts a task, or resumes one that is blocked or in review, and holds its modules. It refuses if a task in `depends_on:` is not done, or if another task holds one of the modules.

### `mwp task block`

```sh
mwp task block <TASK ID> <REASON>
```

Stops the task, records the reason and frees its modules for other tasks.

```sh
mwp task block Task-261215-k7m3 "waiting for the payment API key"
```

### `mwp task review`

```sh
mwp task review <TASK ID>
```

Marks a task in progress as waiting for a person. Its modules stay held until the task is closed, started again or blocked.

### `mwp task close`

```sh
mwp task close <TASK ID> [--replanned]
```

Checks the task and moves it to `mwp/tasks/done/`. The task must be in progress or in review. To close, it needs:

- every acceptance criterion checked, each with a line of evidence in the closure;
- the `Done` field of the closure filled in;
- no active transient SPEC that belongs to it;
- `plan_approved:` filled in by a person, for sizes L and XL.

If something is missing, it lists what and changes nothing. It checks that the evidence is there, not that it is true, and it does not run your tests.

Use `--replanned` for a task whose plan failed, after a person agrees. It also accepts a blocked task. Criteria that were not met are marked `- [-]`, and the closure needs a `**Replanning:**` line that explains what happened.

A closed task never changes. If you find a problem later, create a new task that cites it in `refs:`.

## A task from start to finish

```text
open ──start──> in_progress ──close──> done
                  │     ▲
                  │     └──start── blocked or review
                  └──block / review──>
```

The commands, in order. Replace the ID with the one `task new` prints:

```sh
mwp task new "Checkout total" --size M   # create the task, then fill in the file
mwp context Task-261215-k7m3             # see what to read
mwp task start Task-261215-k7m3          # hold its modules

# Make the change, update the modules, check the criteria and fill in the closure.

mwp map --write                          # update the module table
mwp lint                                 # check the documents
mwp task close Task-261215-k7m3          # check the task and close it
```

With an agent, "Execute Task-261215-k7m3" covers everything after the first line.

## Common problems

| Message | What to do |
|---|---|
| `templates not found` or `skills not found` | Put the `templates/` and `skills/` folders back next to the executable |
| `this folder already has an MWP project` | There is nothing to create. To update the skills, see [Where the skills are installed](#where-the-skills-are-installed) |
| `module ... is held by Task-...` | Finish or block that task first. `mwp locks` shows all of them |
| `it depends on Task-..., which is open` | Finish that task first |
| `mwp/map.md is out of date` | Run `mwp map --write` |
| `cannot close Task-...` | Complete each item in the list it prints, and run the command again |
| The agent ignores MWP | Check that its instruction file (`AGENTS.md` or `CLAUDE.md`) tells it to read `mwp/constitution.md`, and that the skills are in its folder |
