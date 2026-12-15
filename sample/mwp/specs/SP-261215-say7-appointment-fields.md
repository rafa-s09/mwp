---
kind: spec
id: SP-261215-say7
lifetime: transient
status: active          # active | incorporated | archived
owner: Task-261215-79he
created: "2026-12-15"
updated: "2026-12-15"
---

# SP-261215-say7 — Appointment fields

## Scope
The fields of an appointment and its possible statuses. The status changes belong to Task-261215-1pbk.

## Specification
> Names, types and values here are exact: implement them as written.

### Fields: `Appointment`
| Field | Type | Required | Default | Constraints | Description |
|---|---|---|---|---|---|
| `id` | text | yes | `crypto.randomUUID()` | unique | Never shown on screen |
| `petId` | text | yes | — | `id` of an existing pet | Pet to be groomed |
| `services` | list | yes | — | 1 or more, not repeated | Values of `service` in SP-261215-1kqy |
| `date` | text | yes | — | `YYYY-MM-DD` | Local date |
| `start` | text | yes | — | `HH:MM`, 24 hours | Local start time |
| `durationMinutes` | number | yes | — | whole number, above 0 | Total duration when it was booked |
| `priceCents` | number | yes | — | whole number, 0 or more | Total price when it was booked |
| `status` | text | yes | `scheduled` | one of the values below | Current status |

### Fixed values: `status`
| Value | Meaning |
|---|---|
| `scheduled` | Booked; the pet has not arrived |
| `in_service` | The pet is being groomed |
| `completed` | The service is finished |
| `cancelled` | Cancelled before it started |
| `no_show` | The pet did not come |

## Related rules and tests
- `appointments#FR-05` to `appointments#FR-07`, implemented by Task-261215-79he

## Open questions
- none

## Closure (transient SPECs only)
- Incorporated into:
- Discarded:
