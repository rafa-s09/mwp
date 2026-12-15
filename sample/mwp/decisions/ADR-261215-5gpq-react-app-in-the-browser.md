---
kind: adr
id: ADR-261215-5gpq
status: proposed        # proposed | accepted | rejected | superseded | deprecated; only a person sets accepted
date: "2026-12-15"      # date of the current status
modules: []
supersedes: []
---

# ADR-261215-5gpq — React app that runs only in the browser

## Context
The shop needs a simple schedule on one computer at the front desk. The project is also a sample: anyone must be able to run it with few steps.

## Options considered
| Criterion | React, no server | React with a server and a database |
|---|---|---|
| What to install | Node.js | Node.js and a database |
| Several computers | No | Yes |
| Effort for the first version | Low | High |

## Decision
1. The app uses React and TypeScript, built with Vite.
2. It has no server of its own, and it makes no request to other sites.
3. Navigation between screens uses React state, without a routing library.

## Consequences
The app runs with `npm` alone. It serves one computer and has no login. Sharing the schedule between computers will need a server and a new ADR.
