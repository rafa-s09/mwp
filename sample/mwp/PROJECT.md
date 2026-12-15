---
kind: project
docs_language: "en"
---

# Pet Grooming Scheduler

## What it is
A schedule for "Bubbles & Paws", a small pet grooming shop. The front desk uses it to register owners and pets, book baths and haircuts at free times, and follow the day.

## Stack
- Language / framework: TypeScript, React, Vite
- Database: none; the data stays in the browser's `localStorage`
- Test framework: Vitest

## Architecture Overview

One web page, without a server. `customers`, `services` and `appointments` hold the business rules as pure functions. `storage` saves and loads the data. `ui` has the screens, keeps the current data and connects the other modules. The code of each module is in `src/<module>/`, and its tests are in `tests/<module>/`. See `map.md` for the module index.

## How to run
Task-261215-hbw4 creates the app and replaces this line with the real commands:
- Install: to be defined
- Run: to be defined
- Build: to be defined
- Lint: to be defined
- Test everything: to be defined
- Test one module: to be defined

## Out of scope
- Use on several computers, and login
- Online booking by the owners
- Payments, invoices and stock
- More than one groomer at the same time
- Holidays and special opening hours
- Messages or reminders to the owners
