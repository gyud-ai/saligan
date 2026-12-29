# Testing style guide

This guide covers how we check that Saligan does what it promises: with tests, with models in TLA+, and with proofs in Verus. It applies whether a person or an AI does the work. The [Rust style guide](RUST_STYLE.md) covers how we write the code.

The examples are made up, and none come from Saligan itself.

## Which method to use

No single method covers everything, so we use several. Start from the question you need to answer:

| Question | Method | What it can't tell you |
|---|---|---|
| Do the rules still work when messages are lost or repeated, something crashes, or a server is restored? | A TLA+ model | Whether the code follows the model |
| Does one important rule in the code always do what it promises? | A Verus proof | Whether the promise is the right one, or what happens across crashes and retries |
| Can someone take a step that isn't allowed? | Rust's types, and examples that must not compile | Anything the types don't express |
| Does a rule hold for many inputs? | Tests with generated cases | Anything about the cases that weren't tried |
| Can a strange file or message crash us? | Fuzzing, and Kani for small parts | Fuzzing says nothing about input it didn't try |
| Do our fingerprints, hash trees and signatures follow the public standards? | The standards' own examples, and another project's tool | Anything the examples don't cover |
| Does saving and restoring work? | Tests on real databases | Whether every database, disk and setup behaves the same |

For a new ledger rule, work in this order:

1. Write the rule and its promise in plain words.
2. Model it in TLA+, and fix the rule until the model passes.
3. Write the code as a plain function, with tests.
4. If it's one of the most important rules, prove it with Verus.

A change to a rule starts at step 1 again. Update the model before the code.

## Tests

### Test rules as well as examples

Use generated made-up cases for rules that must always hold.

**Don't** stop at one example:

```rust
fn price(grams: u32) -> u32 {
    100 + grams / 100
}

#[test]
fn heavier_costs_more() {
    assert!(price(2_000) > price(1_000));
}
```

**Do** also test the rule itself, on many cases:

```rust
fn price(grams: u32) -> u32 {
    100 + grams / 100
}

#[test]
fn heavier_never_costs_less() {
    for grams in 0..20_000 {
        assert!(price(grams + 1) >= price(grams), "at {grams} g");
    }
}
```

Where there are too many cases to try them all, generate random ones, and print the case that failed.

### Test what must not compile

Check that forbidden steps don't compile.

**Don't** only write it in a comment:

```rust
/// Please don't call this before the parcel is shipped.
pub fn deliver() {}
```

**Do** add an example that must fail to compile. `cargo test` runs it, and fails if it ever compiles. Name the expected error, so that a typing mistake doesn't pass as success. Stable Rust doesn't check that number yet, so look at the error yourself when you write the example:

````rust
pub struct Packed;
pub struct Shipped;
pub struct Parcel<State>(pub State);

/// A packed parcel can't be delivered:
///
/// ```compile_fail,E0599
/// use parcels::{Packed, Parcel};
///
/// Parcel(Packed).deliver();
/// ```
impl Parcel<Shipped> {
    pub fn deliver(self) {}
}
````

### Test every adapter in the same way

Write the tests once, and run them against every adapter: the real databases as well as the in-memory one. A test that passes only in memory says nothing about a real database.

### Test the failures

For anything that sends or saves, also test what happens when a message is lost, repeated or late, and when the program stops halfway. Tests control the clock and the network themselves, so that a failure can be repeated.

## Models in TLA+

### Model before you build

Write the model before the code. A mistake in the rules is cheaper to fix in a page of TLA+ than in a working system.

### Let things go wrong

A model is useful only if it includes the problems we expect.

**Don't** model a perfect network. This passes, but says nothing about lost or repeated notices:

```tla
\* Sends and counts in one step, so nothing can go wrong in between.
SendAndCount(p) ==
    /\ counted' = counted \cup {p}
    /\ total' = total + 1
```

**Do** let a notice arrive late, more than once, or never:

```tla
---- MODULE ParcelCount ----
\* A depot sends a notice for each parcel, and an office counts the parcels.
\*
\* Covers: notices that are lost, repeated, late or out of order.
\* Checked for: one depot, one office and three parcels.
\* Doesn't cover: restarts, or whether every notice arrives in the end.
EXTENDS Naturals, FiniteSets

CONSTANT Parcels
VARIABLES sent, counted, total

Init ==
    /\ sent = {}
    /\ counted = {}
    /\ total = 0

Send(p) ==
    /\ sent' = sent \cup {p}
    /\ UNCHANGED <<counted, total>>

\* A notice stays in `sent`, so it can arrive again. It may also never arrive.
Receive(p) ==
    /\ p \in sent
    /\ p \notin counted  \* The rule: count each parcel once.
    /\ counted' = counted \cup {p}
    /\ total' = total + 1
    /\ UNCHANGED sent

Next == \E p \in Parcels : Send(p) \/ Receive(p)

\* The promise.
CountedOnce == total = Cardinality(counted)
====
```

Its settings file for TLC, the model checker:

```text
CONSTANT Parcels = {p1, p2, p3}
INIT Init
NEXT Next
INVARIANT CountedOnce
```

### Say what the model covers

Start every model with what it covers, the sizes it was checked for, and what it leaves out, as above. A result for three parcels isn't a result for any number of parcels.

### Check that the model can fail

A model that can't fail proves nothing. For each rule, switch it off and check that the promise it protects breaks. In the example, remove the line marked "The rule". TLC should then show a parcel that's counted twice.

Also check that the model reaches the situations you care about. If a step can never happen, every promise about it passes.

### Compare the code with the model

A model describes the rules, not the code. Record what the code does in tests with lost, repeated and late messages, and let TLC check that the model allows each step. This finds mistakes in the runs we record, not in every possible run.

## Proofs in Verus

### Prove small, plain functions

Verus doesn't support async code, and works best on small functions. The [Rust style guide](RUST_STYLE.md) already asks for rules that are plain functions, so prove those. Leave networks, databases and reading messages to the other methods.

### Promise enough

Verus proves exactly what `ensures` says, so a weak promise gives a weak proof.

**Don't** promise less than you mean. A function that always returns 0 would pass this too:

```rust,ignore
use vstd::prelude::*;

verus! {

fn room_left(capacity: u32, loaded: u32) -> (left: u32)
    ensures
        left <= capacity,
{
    if loaded <= capacity { capacity - loaded } else { 0 }
}

} // verus!
```

**Do** promise the full answer for every case:

```rust,ignore
use vstd::prelude::*;

verus! {

fn room_left(capacity: u32, loaded: u32) -> (left: u32)
    ensures
        loaded <= capacity ==> left == capacity - loaded,
        loaded > capacity ==> left == 0,
{
    if loaded <= capacity { capacity - loaded } else { 0 }
}

} // verus!
```

To test a promise, change the code so that it's wrong. The proof should fail.

### Leave no assumptions

`assume` tells Verus to believe something without proof. It's fine while you work, but a finished proof has none. Run Verus with `--no-cheating`, which rejects any that are left.

**Don't** finish with an assumption:

```rust,ignore
assume(loaded <= capacity);
```

**Do** handle the other case, or make it a condition that every caller has to meet:

```rust,ignore
requires
    loaded <= capacity,
```

Verus doesn't check that condition in callers that it doesn't verify. Where ordinary Rust code calls the function, handle the case instead.

If a proof has to trust something else, such as a library, say so beside the proof.

## What we may say about the results

- Say only what has passed, for the exact version it passed on.
- Name the limits in the same place as the result.
- Call Saligan "tamper-evident" and "experimental".
- Never write "bug-free", "fully verified", "never loses data", "tamper-proof", "immutable", "unhackable", "court-proof" or "blockchain-secured".

**Don't:** "Saligan is formally verified."

**Do:** "The rules for adding entries are modeled in TLA+ and checked for every case within the limits listed here," once that's true.
