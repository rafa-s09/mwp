---
name: mwp-new
description: Build the MWP of a new project together with the person, through a guided conversation about their idea. The agent asks, the person answers, and each agreed answer becomes a document (PROJECT, glossary, modules, ADRs, first tasks). Use when someone has an idea for a system, app or game and wants to plan, structure or start it with MWP, or asks for help to define it. For a project that already has code, use mwp-adopt.
---

# Creating an MWP project from an idea

You ask, the person answers, and together you turn the idea into an MWP project ready for its first task. Follow `mwp/constitution.md` and the `mwp` skill for everything not covered here.

**This skill writes no code.** It ends when the first tasks are ready.

## How to talk

- **Speak the person's language**, in plain words. They know the idea, not necessarily MWP or programming. Explain a technical term the first time you need it.
- **One subject at a time**, with one to three short questions per message. Never send a questionnaire.
- **Start from what they already said.** Never ask what they have answered, and let each answer lead the next question.
- **Make answering easy.** When there are common answers, offer two to four options, with the one you recommend first and why.
- **"I don't know" is a valid answer.** Suggest a simple choice, say it can change later, and let them decide.
- **Ask for examples.** "Tell me about a real order, from start to finish" reveals more than "what are the rules?".
- **Point out problems kindly**: contradictions, missing cases, a first version that is too big. The person decides.
- **Never fill a gap in silence.** What you assumed, you say. What nobody decided stays open.
- **Recap before writing.** At the end of each stage, say in a few lines what you understood, ask if it is right, and only then write the documents.

Open the conversation by saying how it works: there are six short stages, they can skip one, come back or stop at any time, and everything agreed is saved as you go. Then ask about the idea.

If the idea is a quick prototype or a throwaway script, say that MWP is probably not worth it, and ask if they want to go on.

## The stages

### 1. The idea

Find out who it is for, what problem it solves, how people deal with it today, and the smallest version that would already be useful. Ask what it will **not** do.

After the recap, run `mwp init --name "<project name>"` in the project's folder if there is no `mwp/` yet. Then write *What it is* and *Out of scope* in `mwp/PROJECT.md`, and the `description` in `mwp/PROJECT.manifest`.

### 2. The words

List the things the system deals with (customer, order, character, match) and who uses it. Ask about any word with two meanings, or two words for the same thing.

Write in `mwp/glossary.md` only the terms that could be misunderstood.

### 3. The rules

Follow one real example from start to finish. Then explore around it:

- What can go wrong, and what happens then?
- Are there limits, deadlines, calculations or approvals?
- Who can do, see or change what?
- Which states does each thing go through?
- Is there personal data, money or a legal obligation? If so, say that a specialist should confirm those rules.

Go deep only in the first version. Note the rest as later ideas.

Keep the agreed rules in the conversation for now: they go into the modules in stage 4.

### 4. The modules

Propose the parts of the system, each with one clear responsibility: a table with ID, type, what it takes care of and what it depends on. Use as few as possible, often two to five in a first version. Explain each boundary in one line and adjust it with the person.

After the approval, create each module from its template:

- Fill in the front matter, with the `code:` and `tests:` paths planned for it.
- Write every rule agreed in stage 3 for the first version, each in one module, **marked as planned**: `- **FR-01** *(planned)* Two owners cannot have the same phone.` Stage 6 adds the task to the mark.
- A module describes the system as it is today, and nothing exists yet. So add this note below the ones at the top of each module:

  > A rule marked *planned* is agreed, but **is not in the code yet**. That is not a conflict between the code and this module: the task in the mark implements it and removes the mark.

- Fill in *States and transitions* and *Known pitfalls* with what was agreed. If the states are planned, say so above the table. Leave later ideas out.
- Leave the `## Tests` table empty: each test enters it with the task that creates it.
- Put `<date> | — | Module defined, with its rules planned` in the changelog. This is the structuring work of the project's owners, so it needs no task.
- Delete the sections that do not apply, and run `mwp map --write`.

### 5. The technical choices

Ask what the person or team already knows, where it must run, and what limits there are (budget, deadline, existing systems). Then recommend one simple stack, with the reason and one alternative.

Write the stack and architecture in `mwp/PROJECT.md`. Go through the `{{placeholders}}` of `mwp/constitution.md` with the person, suggesting a value for each: it holds **their** rules. The commands in *How to run* stay open until the first task creates the project.

A choice that is hard to undo and had a real alternative becomes an **ADR**, with the reason the person gave. Write it as `proposed`.

### 6. The first tasks

Propose a short ordered list, in which each task delivers something the person can see or check:

1. The first creates the empty project, makes it run, and fills in the commands in `mwp/PROJECT.md`. It is usually size S.
2. The next ones build the first version, one behavior at a time.

After the approval, create them with `mwp task new` and fill them in as the `mwp` skill explains:

- **Every planned rule belongs to exactly one task.** Cite it in *Changes rules*, without repeating its text: "none; implements `orders#FR-01`, which the module describes as *planned*". In the short template, say it in the goal.
- Add the task to the mark in the module: `*(planned: Task-261215-k7m3)*`. Do the same for planned states.
- The `[doc]` criterion says that the task removes its *planned* marks.
- Turn the exceptions and limits into acceptance criteria.
- Use `depends_on:` for the order.
- Exact details, like the fields of an entity, go in a transient SPEC owned by the task.

Do not create tasks for the later ideas. List them for the person.

## Stopping and resuming

Save each stage as soon as it is confirmed. If the person stops in stage 3, offer to save the agreed rules first, in `mwp/content/notes.md`; delete that file, with their consent, once the modules hold everything.

To resume, read what is in `mwp/`, run `mwp lint` to find the `{{placeholders}}` still open, recap in a few lines and continue from the first incomplete stage.

## Finishing

Check that every *planned* mark names a task and that this task cites the rule. Run `mwp map --check` and `mwp lint`, and fix the errors. Warnings about code paths that do not exist yet are expected. Then tell the person:

- what the project is, in two or three sentences, as a last check;
- the modules and the tasks created, in order;
- the ADRs waiting for them: only a person changes `status:` to `accepted`;
- what is still open, what you assumed, and the ideas left for later.

End by asking if they want to start the first task. Without a yes, stop there.
