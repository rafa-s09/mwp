<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/icone/icon-dark.svg">
    <img src="assets/icone/icon.svg" alt="Module Work Plan" width="140">
  </picture>
</p>

<h1 align="center">Module Work Plan v2.0</h1>

<p align="center"><strong>Context management and task execution system for AI agents.</strong></p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache%202.0-202B3C" alt="License: Apache 2.0"></a>
  <img src="https://img.shields.io/badge/rust-1.95%2B-E4572E" alt="Rust 1.95+">
</p>

---

**Module Work Plan (MWP)** provides a structured way to organize project knowledge, manage tasks, and control how AI agents interact with a project's development process.

Rather than relying on large, unstructured instructions or keeping all project information in an agent's context window, MWP organizes information into a structured, interconnected documentation system. Agents retrieve the context they need, work within defined boundaries, and maintain consistency throughout the development lifecycle.

## Why MWP?

AI agents can write code, analyze systems, and perform complex tasks. However, working effectively on larger projects requires more than code generation. Agents need access to reliable project knowledge, clear task definitions, architectural decisions, and an understanding of how different parts of a system relate to each other.

MWP addresses this by making project context explicit, structured, and accessible.

## Core Principles

- **Context over prompts:** Store project knowledge in structured documentation instead of relying on increasingly large instructions.
- **Agent-first design:** Build workflows around how AI agents consume information and execute tasks.
- **Controlled execution:** Define task boundaries, dependencies, and execution states.
- **Documentation as source of truth:** Keep project knowledge accessible, transparent, and editable through plain-text files.
- **Context efficiency:** Provide agents with relevant information instead of loading the entire project into their context window.
- **Scalability:** Adapt the documentation structure to different project sizes without imposing unnecessary complexity.

## Philosophy

MWP is built around a simple idea:

**An AI agent should understand the project before changing it, know exactly what it is expected to do, and have access to the information required to do it.**

The goal is not to replace existing development tools or introduce another project management platform. It is to establish a reliable foundation for AI-assisted software development.


## Documentation

- [Client guide](assets/docs/client-guide.md): how to install the CLI, its commands and how to use the agent skills.
- [Sample project](sample/README.md): a pet grooming scheduler, fully documented with MWP and ready to build task by task.

## License

[Apache 2.0](LICENSE)
