---
kind: spec
id: SP-261215-66fe
lifetime: durable
status: active          # active | incorporated | archived
owner: storage
created: "2026-12-15"
updated: "2026-12-15"
---

# SP-261215-66fe — Saved data format

## Scope
The JSON kept in the browser and in the backup file. The fields of each item belong to its own module.
Task-261215-bg1t implements it, and Task-261215-e85c reuses it for the backup file.

## Specification
> Names, types and values here are exact: implement them as written.

### Where it is kept
- Browser: one `localStorage` entry, with the key `pet-grooming`.
- Backup file: `pet-grooming-<YYYY-MM-DD>.json`, with the same content.

### Fields: saved data
| Field | Type | Required | Default | Constraints | Description |
|---|---|---|---|---|---|
| `version` | number | yes | `1` | exactly `1` | Version of this format |
| `owners` | list | yes | `[]` | — | Owners |
| `pets` | list | yes | `[]` | — | Pets |
| `appointments` | list | yes | `[]` | — | Appointments, in any status |

Example with no data:
```json
{ "version": 1, "owners": [], "pets": [], "appointments": [] }
```

### Result of loading
| Result | When |
|---|---|
| The data | The content follows this format |
| The default data | There is no entry |
| Error `invalid` | It is not JSON, or a field is missing or has the wrong type |
| Error `unknown_version` | `version` is a number other than `1` |

## Related rules and tests
- `storage#FR-01` to `storage#FR-04`, implemented by Task-261215-bg1t
- `storage#FR-05` and `storage#FR-06`, implemented by Task-261215-e85c

## Open questions
- none
