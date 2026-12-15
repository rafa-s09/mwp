---
kind: module
id: "{{module-id}}"            # kebab-case, same as the file name; never changes
type: "{{domain | ui | api | infra | lib}}"
summary: "{{Responsibility in one line.}}"
code: ["{{src/...}}"]
tests: ["{{tests/...}}"]
specs: []                      # IDs of the durable SPECs that extend this module
depends_on: []                 # IDs of the modules this one uses
updated: "{{YYYY-MM-DD}}"
---

# {{Module name}}

> Describe how the module behaves now, not how it will behave or how the code is written.
> Rule IDs are never renumbered or reused: tasks, SPECs and tests cite them as `module-id#FR-01`.
> Delete the sections that do not apply, except `## Tests` and `## Changelog`.

## Functional rules
- **FR-01** {{One verifiable rule, with its exceptions.}}

## Non-functional rules
- **NFR-01** {{Measurable rule, with the number and the condition.}}

## States and transitions
| From | Event | To | Condition |
|---|---|---|---|
| `{{state}}` | {{what happens}} | `{{state}}` | {{rule ID or —}} |

## Contracts / interfaces
{{Functions, endpoints or events other modules use. For exact fields and payloads, cite the SPEC or the code.}}

## Tests
| ID | Covers | Scenario | File |
|---|---|---|---|
| {{TEST-YYMMDD-xxxx}} | {{FR-01}} | {{One-line scenario}} | `{{tests/...}}` |

## Related decisions
- {{ADR-YYMMDD-xxxx}} — {{Title}}

## Known pitfalls
- {{What has broken before or is not obvious.}}

## Changelog
| Date | Task | Change |
|---|---|---|
| {{YYYY-MM-DD}} | {{Task-YYMMDD-xxxx}} | {{Change in behavior, with the rule ID}} |
