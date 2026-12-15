---
kind: task
id: "{{Task-YYMMDD-xxxx}}"
status: open            # open | in_progress | blocked | review | done | replanned
size: S                 # XS | S
modules: []             # modules the task may write; locked while it is in_progress or review
external: []            # company work codes (Jira, ticket...); optional
# Add any other field of the full template when the task needs it; a missing field counts as empty.
---

# {{Task-YYMMDD-xxxx}} — {{Title}}

## Goal
{{One or two lines. If it changes a rule, say which one: `module-id#FR-01`: old behavior → new behavior.}}

## Acceptance criteria
- [ ] AC-1 [{{auto: TEST-YYMMDD-xxxx | manual}}] {{Observable result, and how to verify it if manual.}}
- [ ] AC-2 [regression] All TESTs of the modules in `modules:` pass.
- [ ] AC-3 [doc] Affected modules and their changelog updated, or none affected.

## Closure
- **Done:**
- **Acceptance evidence:** <!-- one line per criterion: AC-N, command or check, result -->
- **Notes:** <!-- pending criteria, deviations, modules read outside the manifest, suggested tasks; or none -->
