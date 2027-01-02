# Saligan

Saligan is an open source audit ledger, written in Rust, for software whose records other people need to check. We call that software the *host application*. Saligan will keep a record of who did what, and when, so that an outsider, such as an auditor, can see for themselves whether it was changed later.

The name is Filipino for a basis or foundation.

> **Status: experimental, and still being designed.** There is nothing to install yet. Only the hash tree and the checkpoints have code. The features below are what we plan to build, not what works today. Don't rely on Saligan for real data.

## What we're building

Someone who runs a system can often change its records without anyone noticing. Saligan aims to be *tamper-evident*: someone with enough access can still change the records, but the change shows to anyone who holds an earlier signed summary.

The first release, 0.1, is planned to include:

- **One step with the host application's own change.** When the host application saves a change, Saligan adds an entry in the same database transaction: a number and a sealed fingerprint of what happened. PostgreSQL and SQLCipher come first, and other databases can be added through adapters.
- **Signed summaries.** The server regularly signs a short summary, called a checkpoint. Checkpoints follow the public [C2SP](https://c2sp.org/) formats, and carry both an Ed25519 signature and an ML-DSA-44 one, which is NIST's quantum-safe standard.
- **Independent witnesses.** Others check that nothing in earlier checkpoints was changed or removed, sign the new one and keep a copy. Saligan can't check that they are independent, so choose them with care. Checkpoints carry no personal details. They do show the domain of whoever runs the server, so witnesses can learn who a customer is only if that customer runs it.
- **A separate checking tool.** Anyone with an export and the witnesses' copies can check, offline, whether they match. For each check, the tool says passed, failed, not checked or contents deleted.
- **Contents that can be deleted.** An event's contents can be deleted while its entry stays, and the rest can still be checked.
- **Honest restores.** After a server is restored from a backup, the old ledger is closed and a new one starts, so that the gap shows. This part is still a proposal.

"Sealed" means fingerprinted with a secret. It doesn't mean encrypted. We don't invent our own cryptography, and Saligan doesn't use a blockchain.

## What it can't do

Even when it works as planned, Saligan won't:

- Show that a record was true, or that everything was recorded.
- Protect entries made since the last checkpoint that witnesses signed.
- Show outsiders that one of several ledgers lost entries, until someone runs the checking tool. Witnesses check only the list of ledgers, called the register.
- Say how much was lost in a restore, only that something may be missing.
- Hold up if enough witnesses work together with whoever runs the system.
- Prove when something was done. Times come from computers' own clocks.
- Find every copied server at once, or at all.
- Remove copies of deleted contents from backups, exports or logs. The host application has to do that.
- Hide activity from witnesses. They see how many ledgers there are and how fast each one grows, under random codes.

## How we plan to check it

| What | How | Today |
|---|---|---|
| The ledger's rules, including crashes, witnesses and restores | Modeled in TLA+ before we build them | Five [models](models/README.md) cover, at small sizes and one at a time, crashes and restores, one ledger that fails and its repair, a server or witness that lies, a change of the server's keys, and new signing rules |
| Hash trees | Another project's examples, and a comparison with Go's library | Examples with up to 8 entries, and every root hash and proof up to 100 entries |
| Checkpoints and their signatures | The standards' own examples, and another project's tool | One example in each of two standards, and one checkpoint each way with [Torchwood](https://github.com/FiloSottile/torchwood). [What is covered](docs/specs/c2sp.md) |
| Fingerprints | The standards' own examples, and another project's tool | Not started |
| Steps that aren't allowed | Rust's types, so that they don't compile | Started, in the hash tree and checkpoints |
| Saving and restoring | Tests on real databases | Not started |
| The whole design and code | An outside security review, before real data | Not started |

Models and tests have limits. A model covers only the cases it describes, and a test covers only what it tries. We'll publish those limits beside each result, and we won't claim a check before it has passed. The [testing style guide](docs/TESTING_STYLE.md) explains how we use each method.

## Running the checks

You need the latest stable [Rust](https://rust-lang.org/tools/install/), with `clippy` and `rustfmt`, and a C compiler for the library that signs. From the top folder, run:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps --locked
```

[CI](.github/workflows/rust.yml) runs the same commands. It also compares our hash tree with [Go's library](crates/saligan/interop/tree_test.go) for transparency logs, and exchanges checkpoints with [Torchwood](crates/saligan/interop/checkpoint_test.go).

The models have [checks of their own](models/README.md).

## Taking part

- **Questions, ideas and problems:** open an issue. Comments on the [proposed design](docs/specs/design/README.md) are especially useful now.
- **Changes:** read [CONTRIBUTING.md](CONTRIBUTING.md) first. For now, only maintainers can open pull requests.
- **Security problems:** report them privately, as [SECURITY.md](SECURITY.md) explains.
- **AI:** we use AI to prepare much of our work, and a named person takes responsibility for every change. The rules are in [AI_POLICY.md](AI_POLICY.md).
- **Behavior:** everyone here follows the [code of conduct](CODE_OF_CONDUCT.md).

## License

Saligan is licensed under the [Apache License 2.0](LICENSE). The code of conduct is adapted from the Contributor Covenant and has its own license, named at the end of that file.
