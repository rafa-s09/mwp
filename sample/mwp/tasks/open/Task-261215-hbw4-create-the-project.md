---
kind: task
id: Task-261215-hbw4
status: open
size: S
created: "2026-12-15"
depends_on: []
modules: [ui]
decisions: [ADR-261215-5gpq]
---

# Task-261215-hbw4 — Create the project

## Goal
Create the empty React app, so the next tasks have where to work. `ui#FR-01`: none → every screen shows a header with the logo and the name "Bubbles & Paws".

- Use Vite with React and TypeScript, plus Vitest and ESLint.
- This folder already has files. Keep `AGENTS.md`, `README.md`, `mwp/`, `.agents/` and `.claude/` as they are: Vite's own README and example screens are not needed.
- The logo is `mwp/content/logo.svg`. Copy it into the code's asset folder.
- Create a `.gitignore` with at least `node_modules` and `dist`.

## Acceptance criteria
- [ ] AC-1 [manual] The app opens with the logo and the name. Verify: run the command under *Run* in `mwp/PROJECT.md`, open the address it prints and look at the header.
- [ ] AC-2 [manual] The build, lint and test commands finish without errors, even with no test yet. Verify: run the three commands.
- [ ] AC-3 [doc] *How to run* in `mwp/PROJECT.md` has the real commands, and the `ui` module has `FR-01` and its changelog updated.

## Closure
- **Done:**
- **Acceptance evidence:** <!-- one line per criterion: AC-N, command or check, result -->
- **Notes:** <!-- pending criteria, deviations, modules read outside the manifest, suggested tasks; or none -->
