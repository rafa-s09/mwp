---
kind: adr
id: ADR-261215-hh6d
status: proposed        # proposed | accepted | rejected | superseded | deprecated; only a person sets accepted
date: "2026-12-15"      # date of the current status
modules: []
supersedes: []
---

# ADR-261215-hh6d — Local dates as text and money in cents

## Context
In JavaScript, `new Date("2026-12-15")` means midnight in UTC, which is still the day before in the Americas. Decimal numbers also cause errors in money: `0.1 + 0.2` is not `0.3`.

## Decision
1. Dates are text in the format `YYYY-MM-DD`, and times are text in the format `HH:MM`, both in the computer's local time.
2. To find the day of the week, build the date from its parts: `new Date(year, month - 1, day)`.
3. Money is a whole number of cents. It becomes decimal only when shown on screen.
4. Prices are shown in US dollars, like `$112.50`.

## Consequences
Dates and times can be compared and sorted as text. Every screen formats prices and dates with the same shared functions.
