---
kind: adr
id: ADR-261215-8nmz
status: proposed        # proposed | accepted | rejected | superseded | deprecated; only a person sets accepted
date: "2026-12-15"      # date of the current status
modules: []
supersedes: []
---

# ADR-261215-8nmz — Business rules stay outside React

## Context
Rules about times, prices and statuses are easy to get wrong. Mixed with screens, they are also hard to test.

## Decision
1. The rules of `customers`, `services` and `appointments` are pure functions: they receive the data and return new data or an error, and change nothing else.
2. These modules do not import React, `storage` or `ui`.
3. The current date and time and new IDs are received as arguments, never read inside the functions.
4. Only `ui` keeps the state and calls `storage`.

## Consequences
Every rule can be tested without a browser. The screens only show data and call functions. Each function receives more arguments.
