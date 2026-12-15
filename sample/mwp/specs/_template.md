---
kind: spec
id: "{{SP-YYMMDD-xxxx}}"
lifetime: "{{durable | transient}}"   # durable: extends a module; transient: serves one task
status: active                        # active | incorporated | archived
owner: "{{module-id | Task-YYMMDD-xxxx}}"   # module if durable, task if transient
created: "{{YYYY-MM-DD}}"
updated: "{{YYYY-MM-DD}}"
---

# {{SP-YYMMDD-xxxx}} — {{Title}}

## Scope
{{What this SPEC covers and what it does not.}}

## Specification
> Names, types and values here are exact: implement them as written.
> Keep only the blocks that apply, repeat them as needed and delete the rest.
> Business rules stay in the module; cite them by ID instead of copying them.
> If the code already defines this clearly (a migration, an OpenAPI file), link to it and write only what it does not say.

### Fields: {{entity, like `customers` or `Character`}}
| Field | Type | Required | Default | Constraints | Description |
|---|---|---|---|---|---|
| `{{name}}` | {{type}} | {{yes / no}} | {{value or —}} | {{unique, range, length, reference, or —}} | {{Meaning, with the unit if any}} |

### Contract: `{{METHOD /path, event or function}}`
Request:
```json
{{exact example}}
```

| Response | When | Body |
|---|---|---|
| `{{status or result}}` | {{condition}} | {{exact body, or the block below that shows it}} |

### Fixed values: {{list, like `order_status`}}
| Value | Meaning |
|---|---|
| `{{value}}` | {{Meaning}} |

### {{Algorithm, file format, plan or other}}
{{Numbered steps, formulas or layout, with at least one example of input and output when it computes something.}}

## Related rules and tests
- {{module-id#FR-XX}}: {{TEST-YYMMDD-xxxx}}

## Open questions
- {{Question that needs a decision before implementing.}}

## Closure (transient SPECs only)
- Incorporated into: {{...}}
- Discarded: {{...}}
