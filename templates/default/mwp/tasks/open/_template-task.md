---
kind: task
id: "{{Task-YYMMDD-xxxx}}"
status: open            # open | in_progress | blocked | review | done | replanned
blocked_reason:         # required when status is blocked
size: M                 # M | L | XL; for XS and S use the short template
plan_approved:          # L and XL only: name and date, written by a person, never by an agent
created: "{{YYYY-MM-DD}}"
depends_on: []          # tasks that must be done before this one starts
modules: []             # modules the task may write; locked while it is in_progress or review
reads: []               # extra modules to read, not write
specs: []
decisions: []           # ADRs that apply
refs: []                # earlier tasks that explain this one
modifies_tests: []      # existing TESTs the task may change; justify each in Scope
external: []            # company work codes (Jira, ticket...); optional
---

# {{Task-YYMMDD-xxxx}} — {{Title}}

## Goal
{{What and why, in 2 to 4 lines.}}

## Scope
- Includes: {{...}}
- Excludes: {{...}}
- Changes rules: {{`module-id#FR-01`: old behavior → new behavior, or none}}
- New dependencies: {{library and why, or none}}

## Acceptance criteria
> Each criterion says how it is verified. Check it only with evidence in the closure.

- [ ] AC-1 [auto: {{TEST-YYMMDD-xxxx}}] {{Observable result.}}
- [ ] AC-2 [manual] {{Observable result.}} Verify: {{steps and expected result}}
- [ ] AC-3 [regression] All TESTs of the modules in `modules:` pass.
- [ ] AC-4 [doc] Rules and TESTs registered in the affected modules; `updated:` and changelog updated.

## Plan
> M: optional. L: the agent fills it in and **stops** until a person sets `plan_approved:`.
> XL: as L, but the plan goes into a transient SPEC; cite it here and in `specs:`.

## Closure
> Filled in by the agent when finishing. Write `none` where nothing applies.

- **Done:**
- **Acceptance evidence:** <!-- one line per criterion: AC-N, command or check, result -->
- **Pending manual criteria:** <!-- when status is review: what a person must verify -->
- **TESTs created or changed:**
- **SPECs and ADRs:**
- **Modules read outside the manifest:**
- **Deviations from the plan:**
- **Suggested tasks:**
- **Replanning:** <!-- only when replanned: why the plan failed and the new tasks; mark each criterion not met `- [-] AC-N ... — failed: <reason>` -->
