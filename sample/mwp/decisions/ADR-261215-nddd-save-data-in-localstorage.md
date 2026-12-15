---
kind: adr
id: ADR-261215-nddd
status: proposed        # proposed | accepted | rejected | superseded | deprecated; only a person sets accepted
date: "2026-12-15"      # date of the current status
modules: [storage]
supersedes: []
---

# ADR-261215-nddd — Save the data in localStorage

## Context
The app has no server, and the data must still be there after the browser is closed.

## Options considered
| Criterion | `localStorage` | IndexedDB |
|---|---|---|
| Simplicity | Read and write one text | Asynchronous, with transactions |
| Space | About 5 MB | Much more |
| Enough for one shop | Yes | Yes |

## Decision
1. All the data is saved in `localStorage`, as one JSON text.
2. Only the `storage` module uses `localStorage`.
3. The saved content has a version number, so the format can change later.

## Consequences
The code stays simple. Clearing the browser's data erases the schedule, so the app offers a backup file. Two tabs open at the same time can overwrite each other: the app should be used in one tab.
