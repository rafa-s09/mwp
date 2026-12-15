---
kind: spec
id: SP-261215-s26p
lifetime: transient
status: active          # active | incorporated | archived
owner: Task-261215-vh29
created: "2026-12-15"
updated: "2026-12-15"
---

# SP-261215-s26p — Owner and pet fields

## Scope
The fields of an owner and of a pet. The rules are in the task, under *Changes rules*.

## Specification
> Names, types and values here are exact: implement them as written.

### Fields: `Owner`
| Field | Type | Required | Default | Constraints | Description |
|---|---|---|---|---|---|
| `id` | text | yes | `crypto.randomUUID()` | unique | Never shown on screen |
| `name` | text | yes | — | 1 to 100 characters, trimmed | Full name |
| `phone` | text | yes | — | unique; 8 to 15 digits | Digits only, without spaces or symbols |

### Fields: `Pet`
| Field | Type | Required | Default | Constraints | Description |
|---|---|---|---|---|---|
| `id` | text | yes | `crypto.randomUUID()` | unique | Never shown on screen |
| `ownerId` | text | yes | — | `id` of an existing owner | The pet's owner |
| `name` | text | yes | — | 1 to 50 characters, trimmed | Pet's name |
| `species` | text | yes | — | `dog` or `cat` | Species |
| `size` | text | yes | — | `small`, `medium` or `large` | Sets the price and the duration |
| `notes` | text | no | empty | up to 500 characters | Allergies, behavior and other care |

## Related rules and tests
- `customers#FR-01` to `customers#FR-04`, created by Task-261215-vh29

## Open questions
- none

## Closure (transient SPECs only)
- Incorporated into:
- Discarded:
