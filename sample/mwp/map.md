---
kind: map
---

# Module map

> Index of project modules. This is a navigation aid, not a replacement for module documentation.
>
> The table is generated from module front matter. Do not edit it manually.
> - Run `mwp map --write` to regenerate the table.
> - Run `mwp map --check` to verify it without modifying the file.
> - Rows are sorted by module ID.
> - Missing optional values are represented by `—`.
> - Content outside the markers is preserved.

<!-- mwp:map:begin -->
| ID | Type | Summary | Code | Tests | Depends on |
|---|---|---|---|---|---|
| appointments | domain | Opening hours, available times, bookings and their status. | `src/appointments/**` | `tests/appointments/**` | customers, services |
| customers | domain | Owners and their pets. | `src/customers/**` | `tests/customers/**` | — |
| services | domain | Services offered, with price and duration by pet size. | `src/services/**` | `tests/services/**` | — |
| storage | infra | Saves and loads all the data in the browser. | `src/storage/**` | `tests/storage/**` | — |
| ui | ui | Screens, navigation and the data shown on them. | `src/ui/**`, `src/App.tsx`, `src/main.tsx`, `index.html` | `tests/ui/**` | appointments, customers, services, storage |
<!-- mwp:map:end -->