# The checking tool

The tool works offline and without the servers. It gets:

- the export of one or more ledgers, and of the register if there is one;
- the checkpoints that **the witnesses** give, and their copies of the register;
- a list of the keys to trust, which must not come with the export;
- the server's signature lines for each checkpoint, which may come with the export. A witness may keep only the kind that it checks. Lines are used only if they fit the name, size and hash in the witness's copy. It doesn't matter who supplies them, because they are checked against the trusted keys;
- the names from the outside list, if there is one.

## Results

For each check, the tool says one of these, and why. It never says "verified" for the whole, and it never averages a failure away.

| Result | Meaning |
| --- | --- |
| **Passed** | It was checked, and it is right |
| **Failed** | It was checked, and it is wrong |
| **Not checked** | Something needed for it wasn't there. The tool says what |
| **Contents deleted** | The entry is in place, its contents are gone, and a deletion says so |

Contents that are missing with no deletion recorded are a failure. There are two exceptions, and both are "not checked". The export may say that they were [left out](10-export.md#the-file). Or the ledger is closed and the family's later ledgers weren't all given, because [the deletion would be in one of those](01-entries.md#deleting-an-events-contents).

## The checks

Each result comes with the numbers of the entries it covers. If one part of a check fails and another can't be checked, the result is "failed", and the tool also says what wasn't checked.

| Check | Fails when | Not checked when |
| --- | --- | --- |
| Contents | An event doesn't match its entry, or is missing and no deletion says so | It was left out of the export, or a later ledger that could hold the deletion wasn't given |
| Numbers | In a full check, they have a gap or don't start at 1. In a short check, they don't go on from the saved size without a gap | Only [single entries](#single-entries) were given |
| Opening | Entry 1 isn't an opening, there is another one later, or its bytes break a rule | Its layout version is newer than the tool, or only single entries were given |
| Root | The entries don't give the hash in a round or checkpoint | No witness's copy was given, or the entries come after the last one |
| Server's signatures | Either of the two is missing or wrong, or is from the wrong pair of keys | Its keys aren't on the list |
| Witnesses | No round or checkpoint that was given is [final](02-names-and-checkpoints.md#witnesses) | The list names no witnesses, or the entries come after the last final one |
| Growth | Two rounds or checkpoints of one ledger contradict each other, or a round marks the ledger as failed. Every round is compared, not only the first and last, and also those that aren't final | There is only one, or a proof or a round's contents weren't given |
| Set | A number or line is missing in the register, or a ledger isn't the one registered | There is no register, or it wasn't given |
| Restarts | Another ledger of the family that any witness holds isn't named by any entry, or a size or root is wrong | The witnesses' other ledgers, or the list, weren't given. Or the list or an entry names a ledger that no witness holds, or the confirmation says that the round had no line for it. That applies even if the ledger itself was given. The tool shows the name |
| Confirmed | A checkpoint covers no confirmation where one was needed | The ledger isn't confirmed yet. The tool says since when, and how many rounds were held since |
| Repeats | One idempotency key was used for two changes in ledgers of one family that are both still there | The key was deleted |
| People's signatures | Signing was on and a signature is missing, wrong, for another change, by an unknown key, or by a key that was withdrawn in an earlier entry. Or signing was off and there is one | Signing was off and there is none, the signature's type is unknown to the tool, there is a signature but another event of the same change was deleted or isn't in the export, or the entries that could name or withdraw the key weren't all given. Or a deleted key record could explain the result, as described below |
| Signing policy | A copy differs from the register's, a version lacks approvals, a version names any round but the next one after its entry, or a ledger was late in adopting stricter rules, by [a count of final rounds](04-signing.md#when-a-ledger-is-late) | The register wasn't given. The ledger's own copy is still used. Or whether a ledger was late depends on something that the witnesses' copies don't settle, such as whether or when a round became final |

**A name that is only on the outside list** may belong to a ledger that was never opened, because the name is written there first. It may also belong to one that was lost before any witness saw it. The tool can't tell which, so it doesn't call that a failure.

**When a signing key's record was deleted,** the deletion says whether the key was being added or withdrawn.

- If it was added, a later signature by a key that the tool doesn't know is "not checked" and not "failed".
- If it was withdrawn, later signatures that would otherwise pass are "not checked", because their key may be the one that was withdrawn.
- A signature that is missing or wrong still fails.

A dishonest server could delete such a record to turn a failure into "not checked". So the tool always names the deletion next to each result that it changed.

An entry without an idempotency key passes only if its contents are one of Saligan's own events that have none. If a deletion says that the key was deleted, the entry shows as "contents deleted", and its place in the tree is still checked.

For each new version of the signing policy, the tool shows how many rounds passed before a final one covered it, and the witnesses' times on the final rounds before and after. A long wait may be an honest failure or an operator who kept witnesses away, and the tool can't tell which.

The time saved is shown as the server's claim. The tool points out one that doesn't fit between the rounds around its entry.

The tool lists the witnesses whose signatures it counted, and always says that it can't tell whether they are independent of the operator.

A signature type that isn't quantum-safe is always named in the result.

## Single entries

An export can hold [single entries](10-export.md#rules-for-reading), such as one event for a court, each with a proof of its place. Whoever runs the tool says whether the check is full, short or only of single entries. The export never decides that. Otherwise an operator could leave entries out of a full export, and the tool would accept it as a partial one.

For single entries, the tool checks each one against its proof, and the proof against a round or checkpoint. Everything that needs the other entries is "not checked":

- the numbers of the rest, the opening, repeats, and growth;
- a person's signature, unless every entry of the ledger up to that one was given. Only then does the tool know which keys were added and withdrawn. A signature that is wrong for a key that was given still fails.

## Routine checks

With a register, witnesses don't check that each ledger only grew, so someone has to run the tool regularly. We suggest a short check once a day, and a full one at least once a month. The shorter the wait, the sooner a change shows. It's best run by someone that the operator doesn't control, such as an auditor. Saligan can't tell whether anyone runs it.

There are two kinds of check:

| | Full check | Short check |
| --- | --- | --- |
| Starts from | The first entry | The last checkpoint that this checker accepted and saved itself |
| Register | All of it | Proof that it extends the saved checkpoint, and then every round since |
| Each ledger | Every entry is hashed again, and compared with every round | Proof that it only grew from each round to the next, and the new entries are hashed |
| Misses | Only what the tool [can't show](#what-the-tool-cant-show) | Also a change to an older entry in the database, made after it was last read |

- **The first check is always a full one,** and so is the first after the register starts again. A full check is also needed now and then, because a short one doesn't read old entries again.
- **Looking only at the latest checkpoint isn't enough.** A ledger could shrink in one round and grow back in a later one. So every round since the last check is compared with the one before it.
- **A proof that a ledger only grew is small.** It takes a few dozen hashes at most, even for a ledger with millions of entries. If nothing changed in a ledger, its size and hash are the same and no proof is needed.
- **A ledger fails** if a round marks it as failed, if it got smaller, if its hash changed while its size didn't, or if a proof is wrong. If a proof is missing, the result is "not checked", and the tool names the ledger and the rounds. An operator who hides something may simply not give the proof, so that needs an answer.
- **After a restart, both kinds of check look for a gap.** The new ledger's opening says how far the database still reached, and the last line of the earlier ledger says how far it had got. If the line covers more, or something else, the tool shows the gap. It says how many entries the line has beyond the opening. If the two have the same size but different hashes, or nothing shows that the entries up to the opening are the same, it says that it can't tell how many entries are lost or different. This is needed even if no round was marked as failed, because the earlier ledger may have been closed first. If the confirmation leaves the gap out or gets it wrong, "Restarts" fails.
- **The checker keeps its saved checkpoint and results** where the operator can't change them. Otherwise the next check could start from a false one.

The rounds' contents come from the witnesses. The new entries and the proofs come from the operator, and don't have to be trusted, because they are checked against the rounds. The operator gives out [only what is new](10-export.md#only-what-is-new).

**What the tool saves after a check,** so that the next short one can go on from there:

- the register's checkpoint, and the pair of server keys in use there;
- for every ledger: its number, its name and its last line, because a line has only the number and an export only the name;
- which earlier ledgers each opening and confirmation named, how far they said those had got, and which ledgers still wait for their confirmation;
- the signing policy that each ledger follows, its own [stricter rules](04-signing.md#one-policy-for-all-ledgers), and the signing keys that were added and withdrawn, all as they were at that last line. The next short check reads the entries after it again, so what those changed isn't saved yet. The keys carry no names, but they belong to people, so the file needs care. If such a key's record is deleted later, the tool deletes it here too;
- for the newest version of the signing policy, and every version that is newer than one a ledger still follows: [the deadline](04-signing.md#when-a-ledger-is-late) if it was reached, and every round up to there that covers the version, with whether it counted. The next short check looks up again the ones that didn't, because a late signature can still make them count. If that moves a saved deadline to an earlier round, the entries between the two are "not checked" until a full check;
- every deletion of a signing key's record: which entry recorded it, which entry it was about, and whether the key was being added or withdrawn. Later signatures [depend on it](#the-checks);
- the results, with everything that failed or wasn't checked.

**If a short check needs something from an older entry that isn't saved,** the result is "not checked", and a full check settles it. The tool never guesses.

It doesn't save idempotency keys. So a short check finds repeats among the new entries only, and says "not checked" for a repeat of an older one. A full check covers them all.

## Files from strangers

Every size has a fixed limit. A file that the tool can't read is a failure, never a pass. The [export](10-export.md#rules-for-reading) has the limits and the format.

## What the tool can't show

That a record was true, that everything was recorded, whether the witnesses are independent, or anything about entries that no witness ever covered.
