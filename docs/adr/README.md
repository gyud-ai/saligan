# Decision records

Each page here records one lasting choice about Saligan: what we decided, why, and what else we considered. They're also called architecture decision records, or ADRs.

Write one when undoing the choice later would be costly, such as one of the ledger's rules or formats, what goes into a checkpoint, encryption, or what Saligan promises a host application or an auditor. For a small choice, explain it in the pull request instead. Details of how something works belong in `docs/specs/`.

## Where a record goes

```text
docs/adr/<status>/<class>/<yyyy-mm-dd>-<short-title>.md
```

For example: `docs/adr/proposed/data/2027-01-15-number-parcels-by-depot.md`.

The date is the day the record was first proposed. The file name never changes. When the status changes, the file moves to the other status folder and keeps its class. Fix every link to it in the same change.

| Status folder | Meaning |
|---|---|
| `proposed/` | Open for discussion. Don't rely on it yet |
| `accepted/` | Decided. The code follows it, or will |
| `rejected/` | Decided against, with the reason |
| `archived/` | Kept as history. It no longer applies |

| Class | What the decision is about |
|---|---|
| `architecture` | How the code is divided, and what may depend on what |
| `data` | What we store, sign or export, including the ledger's rules and formats |
| `security` | Encryption, signatures, and who may do what |
| `feature` | Something new that a host application can do |
| `simplification` | Removing something without adding anything new |
| `bug-fix` | A lasting choice made to correct a fault |
| `testing` | How we test, model and prove |
| `process` | Tools, checks and how we work |

A folder that isn't there yet appears with its first record. There is no list of records to keep up to date. To see them all, run `grep -r --include='20*.md' '^Status:' docs/adr`.

## What's in a record

Start from the [template](template.md). Every record begins with a title, its type, status and class. The type is always `project`. A rejected record gives its reason, as in `Status: rejected — too slow on small devices`.

| Status | Sections, in this order |
|---|---|
| Proposed | Problem, Proposal, Alternatives considered, Acceptance criteria, Risks |
| Accepted | Problem, Decision, Alternatives considered, Consequences |
| Rejected | Problem, Proposal, Alternatives considered |

- Settle one question in each record.
- Give the facts and where they come from. Mark a guess as a guess.
- Be fair to the alternatives. If nobody looked at any, say so.
- Name what the choice costs.
- For a ledger rule, name its TLA+ model and what that covers, or say that there isn't one yet.
- Say only what has passed, as the [testing style guide](../TESTING_STYLE.md) explains.

Records are public. Use made-up examples, link only to pages everyone can open, and leave out private products, customers and people's details.

## Who decides

Anyone may suggest a decision, as [CONTRIBUTING.md](../../CONTRIBUTING.md) explains. Only a maintainer accepts or rejects it, in their own words. Silence, finished code or merging a proposal doesn't accept it.

To change an accepted decision, write a new record that links to the old one. The old one moves to `archived/` only once a maintainer has accepted its replacement, with a line `Archived: <yyyy-mm-dd>` under its class.
