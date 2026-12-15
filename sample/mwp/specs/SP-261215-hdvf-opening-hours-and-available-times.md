---
kind: spec
id: SP-261215-hdvf
lifetime: durable
status: active          # active | incorporated | archived
owner: appointments
created: "2026-12-15"
updated: "2026-12-15"
---

# SP-261215-hdvf — Opening hours and available times

## Scope
When the shop is open, and how to find the times a new appointment can start. Holidays are out of scope.
Task-261215-et3j implements it.

## Specification
> Names, types and values here are exact: implement them as written.

### Fixed values: opening hours
| Day | Opens | Closes |
|---|---|---|
| Monday to Friday | `09:00` | `18:00` |
| Saturday | `09:00` | `13:00` |
| Sunday | closed | closed |

### Available times
Input: the date, the duration in minutes, the busy periods of that date (`start` and `end`) and the current date and time.

1. If the shop is closed on that date, the result is empty.
2. List a start every 30 minutes, from the opening time.
3. Remove each start whose end (start + duration) is after the closing time.
4. Remove each start that overlaps a busy period: `start < busy.end` and `end > busy.start`. One appointment may start at the exact time another ends.
5. Remove each start that is not later than the current date and time.

| Date | Duration | Busy | Now | Result |
|---|---|---|---|---|
| 2026-12-15 (Tuesday) | 90 | `10:00` to `11:00` | 2026-12-14 12:00 | `11:00` to `16:30`, every 30 minutes (12 times) |
| 2026-12-19 (Saturday) | 120 | none | 2026-12-14 12:00 | `09:00`, `09:30`, `10:00`, `10:30`, `11:00` |
| 2026-12-15 (Tuesday) | 45 | none | 2026-12-15 16:00 | `16:30`, `17:00` |
| 2026-12-20 (Sunday) | 30 | none | 2026-12-14 12:00 | empty |

## Related rules and tests
- `appointments#FR-01` to `appointments#FR-04`, implemented by Task-261215-et3j

## Open questions
- none
