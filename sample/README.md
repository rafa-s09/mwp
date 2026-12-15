# Sample: Pet Grooming Scheduler

A complete MWP project, **documented and not built yet**. It is a schedule for a small pet grooming shop: owners, pets, services, free times and the agenda of the day.

There is no code here on purpose. Open it with your AI agent and build the app, one task at a time.

The app will run on your computer with React and no server.

## Before you start

You need:

- [Node.js](https://nodejs.org) (an LTS version) and npm;
- an AI agent that reads `AGENTS.md`, or Claude Code;
- the `mwp` client. See the [client guide](https://github.com/rafa-s09/mwp/blob/main/assets/docs/client-guide.md#install).

**Work on a copy.** Copy this folder to another place, so your tasks get their own git history:

```sh
git init
git add .
git commit -m "Start from the MWP sample"
```

## How to build it

1. **Read and accept the decisions.** The four ADRs in [`mwp/decisions/`](mwp/decisions) are `proposed`, because only a person can accept a decision. If you agree with one, change its `status:` to `accepted` and its `date:` to today.
2. **Ask your agent for the first task:** "Execute Task-261215-hbw4." In Claude Code, if it does not recognize the request, start with `/mwp`.
3. **Check the result** and continue with the next task of the list.

The agent stops when it needs you: to check a `[manual]` criterion, to approve the plan of the L task, or when something is not clear.

## Tasks

| # | Task | Size | Needs |
|---|---|---|---|
| 1 | [Create the project](mwp/tasks/open/Task-261215-hbw4-create-the-project.md)<br>`Task-261215-hbw4` | S | — |
| 2 | [Save and load the data](mwp/tasks/open/Task-261215-bg1t-save-and-load-the-data.md)<br>`Task-261215-bg1t` | M | 1 |
| 3 | [Show services and prices](mwp/tasks/open/Task-261215-c5kv-show-services-and-prices.md)<br>`Task-261215-c5kv` | M | 1 |
| 4 | [Register owners and pets](mwp/tasks/open/Task-261215-vh29-register-owners-and-pets.md)<br>`Task-261215-vh29` | M | 2 |
| 5 | [Find available times](mwp/tasks/open/Task-261215-et3j-find-available-times.md)<br>`Task-261215-et3j` | M | 1 |
| 6 | [Book an appointment](mwp/tasks/open/Task-261215-79he-book-an-appointment.md)<br>`Task-261215-79he` | M | 3, 4, 5 |
| 7 | [Show the day agenda](mwp/tasks/open/Task-261215-petr-show-the-day-agenda.md)<br>`Task-261215-petr` | M | 6 |
| 8 | [Follow the appointment progress](mwp/tasks/open/Task-261215-1pbk-follow-the-appointment-progress.md)<br>`Task-261215-1pbk` | M | 7 |
| 9 | [Reschedule an appointment](mwp/tasks/open/Task-261215-w96s-reschedule-an-appointment.md)<br>`Task-261215-w96s` | M | 8 |
| 10 | [Remove owners and pets](mwp/tasks/open/Task-261215-eamd-remove-owners-and-pets.md)<br>`Task-261215-eamd` | L | 8 |
| 11 | [Export and restore a backup](mwp/tasks/open/Task-261215-e85c-export-and-restore-a-backup.md)<br>`Task-261215-e85c` | M | 4 |
| 12 | [Accept rabbits](mwp/tasks/open/Task-261215-e8ky-accept-rabbits.md)<br>`Task-261215-e8ky` | S | 4 |

After task 6, the app already books appointments. Tasks that do not need each other and change different modules can run at the same time, like 2 and 3. `mwp locks` shows which modules are taken.

## What to look at

| You want to see | Open |
|---|---|
| The whole project in one page | [`mwp/PROJECT.md`](mwp/PROJECT.md) |
| The rules the agent follows | [`mwp/constitution.md`](mwp/constitution.md) |
| How the system is divided | [`mwp/map.md`](mwp/map.md) |
| The rules of one part of the system | [`appointments`](mwp/modules/appointments.md) |
| Exact values that last, in a durable SPEC | [`SP-261215-hdvf`](mwp/specs/SP-261215-hdvf-opening-hours-and-available-times.md) |
| Details for one task, in a transient SPEC | [`SP-261215-say7`](mwp/specs/SP-261215-say7-appointment-fields.md) |
| A decision and its reasons | [`ADR-261215-hh6d`](mwp/decisions/ADR-261215-hh6d-local-dates-and-money-in-cents.md) |
| A task that changes an existing rule | [`Task-261215-e8ky`](mwp/tasks/open/Task-261215-e8ky-accept-rabbits.md) |
| A task whose plan needs approval | [`Task-261215-eamd`](mwp/tasks/open/Task-261215-eamd-remove-owners-and-pets.md) |

A module describes the system **as it is today**, and there is no code yet. So each rule in the modules has a *planned* mark with the task that implements it. The task removes the mark when the rule is in the code.

`mwp lint` starts with warnings about code paths that do not exist yet. They disappear as the tasks create the code.
