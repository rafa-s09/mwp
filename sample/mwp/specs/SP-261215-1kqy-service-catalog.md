---
kind: spec
id: SP-261215-1kqy
lifetime: durable
status: active          # active | incorporated | archived
owner: services
created: "2026-12-15"
updated: "2026-12-15"
---

# SP-261215-1kqy — Service catalog

## Scope
Services, prices and durations agreed with the shop. How they are added up is a rule of the module.
Task-261215-c5kv implements it.

## Specification
> Names, types and values here are exact: implement them as written.

### Fixed values: `service`
| Value | Name on screen |
|---|---|
| `bath` | Bath |
| `haircut` | Haircut |
| `nail_trim` | Nail trim |

### Price and duration by pet size
Prices are in cents and durations in minutes.

| Service | `small` | `medium` | `large` |
|---|---|---|---|
| `bath` | 4000, 30 min | 5500, 45 min | 7500, 60 min |
| `haircut` | 5000, 45 min | 7000, 60 min | 9000, 90 min |
| `nail_trim` | 2000, 15 min | 2000, 15 min | 2000, 15 min |

### Total of a booking
1. Add the prices and the durations of the chosen services.
2. If both `bath` and `haircut` were chosen, subtract 10% of the sum of these two. The other services have no discount.
3. Round the discount to the nearest cent, half up. With the prices above it is always exact.

| Size | Services | Sum | Discount | Total | Duration |
|---|---|---|---|---|---|
| `medium` | bath | 5500 | 0 | 5500 | 45 min |
| `medium` | bath, haircut | 12500 | 1250 | 11250 | 105 min |
| `large` | bath, haircut, nail_trim | 18500 | 1650 | 16850 | 165 min |

## Related rules and tests
- `services#FR-01` to `services#FR-04`, implemented by Task-261215-c5kv

## Open questions
- none
