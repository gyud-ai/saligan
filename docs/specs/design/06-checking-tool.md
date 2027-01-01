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

Contents that are missing with no deletion recorded are a failure.

## The checks

Each result comes with the numbers of the entries it covers.

| Check | Fails when | Not checked when |
| --- | --- | --- |
| Contents | An event doesn't match its entry | |
| Numbers | They have a gap, or don't start at 1 | |
| Opening | Entry 1 isn't an opening, there is another one later, or its bytes break a rule | Its layout version is newer than the tool |
| Root | The entries don't give the hash in a round or checkpoint | No witness's copy was given, or the entries come after the last one |
| Server's signatures | Either of the two is missing or wrong, or is from the wrong pair of keys | Its keys aren't on the list |
| Witnesses | No round or checkpoint that was given is [final](02-names-and-checkpoints.md#witnesses) | The list names no witnesses, or the entries come after the last final one |
| Growth | Two rounds or checkpoints of one ledger contradict each other. Every round is compared, not only the first and last, and also those that aren't final | There is only one |
| Set | A number or line is missing in the register, or a ledger isn't the one registered | There is no register, or it wasn't given |
| Restarts | Another ledger of the family that any witness holds isn't named by any entry, or a size or root is wrong | The witnesses' other ledgers, or the list, weren't given. Or a name is only on the list, and no entry names it and no witness holds it. The tool shows the name |
| Confirmed | A checkpoint covers no confirmation where one was needed | The ledger isn't confirmed yet. The tool says since when |
| Repeats | One idempotency key was used for two changes in ledgers of one family that are both still there | The key was deleted |
| People's signatures | Signing was on and a signature is missing, wrong, for another change, by an unknown key, or by a key that was withdrawn in an earlier entry. Or signing was off and there is one | Signing was off and there is none, the signature's type is unknown to the tool, or there is a signature but another event of the same change was deleted. Or a deleted key record could explain the result, as described below |
| Signing policy | A copy differs from the register's, a version lacks approvals, a version names any round but the next one after its entry, or a ledger was late in adopting stricter rules, by a limit that is [still open](04-signing.md#one-policy-for-all-ledgers) | The register wasn't given. The ledger's own copy is still used. Or whether a ledger was late depends on something that the witnesses' copies don't settle, such as whether or when a round became final |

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

## Files from strangers

Every size has a fixed limit. A file that the tool can't read is a failure, never a pass. The limits and the export's format aren't settled.

## What the tool can't show

That a record was true, that everything was recorded, whether the witnesses are independent, or anything about entries that no witness ever covered.
