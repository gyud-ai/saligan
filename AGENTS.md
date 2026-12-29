# Instructions for AI agents

- **Before you write or review Rust code,** read the [Rust style guide](docs/RUST_STYLE.md) and follow it.
- **Before you write tests, TLA+ models or Verus proofs, or change one of the ledger's rules,** read the [testing style guide](docs/TESTING_STYLE.md) and follow it. The model comes before the code.
- **Before you add a file,** check where it goes in the project structure below.
- **Before you prepare a contribution,** read the [AI policy](AI_POLICY.md) and [CONTRIBUTING.md](CONTRIBUTING.md). Unless you work for a maintainer, don't open pull requests or issues here, and don't post comments.
- **Before you write or change a decision record,** read the [guide to decision records](docs/adr/README.md).
- **Before you prepare or open a pull request,** follow [create-pr](.agents/skills/create-pr/SKILL.md).

## Project structure

```text
.agents/     skills: instructions for AI agents, one folder each
.claude/     links to those skills, for Claude Code
.github/     GitHub templates and CI
docs/        style guides and other documents
  adr/       decision records
  specs/     specifications and long-term planning
crates/      Rust code, with its tests and Verus proofs
models/      TLA+ models
```

README, LICENSE, SECURITY and similar files stay in the top folder. A folder that isn't there yet appears with its first file.
