# Starting again after a restore

A restored backup, or a second server that takes over without the last changes, loses entries. If the same ledger went on, new entries would take the lost numbers, and witnesses would refuse it. **So the ledger is closed and a new one starts. The gap stays visible, and work goes on.**

This part was modeled in TLA+ for small cases. One [model](../../../models/README.md) covers it with a register, when nobody lies. It says what it leaves out.

## What the host application must provide

| The host application provides | Why |
| --- | --- |
| A history number: 16 random bytes that change after every restore and takeover, and whenever nobody can show that nothing was lost. A single [ledger that failed](03-openings-and-register.md#the-register) is a case of its own, and is still being worked out | A ledger belongs to one history number. If it stays the same after a loss, new entries take the lost numbers |
| An **outside list** of the names of all ledgers, and of the servers' marks, on storage that no restore touches | The names show ledgers that a restore wiped out. The marks help to find copied servers |
| Its own lists of [deletions](01-entries.md#deleting-an-events-contents) and of [withdrawn signing keys](04-signing.md#whose-key-it-is), on storage that no restore touches | A restore can bring deleted contents and stolen keys back |
| A way to alert a person | Some cases must not be settled by software |

The outside list is reached over an [encrypted connection](02-names-and-checkpoints.md#protecting-the-connections). It must show a name or mark to everyone who starts reading after it was written, and must never lose one. Only the servers should be able to write to it, because a false name or mark can stop a server from signing. Whoever runs that storage isn't independent, so it is weaker evidence than the witnesses.

## Opening the new ledger

In this order:

1. Make the new name, save it in the database, and wait until it is safely on the disk.
2. Write the name to the outside list.
3. Read the whole list, and then compare it with the database.
4. Save the opening, which names every other ledger of the family on the list.

Without step 2, a ledger could take changes and be lost in a second restore, and nothing would name it. If two servers read before they write, each can miss the other's name. A stop halfway can leave a name for a ledger that never was. So a name on the list means only that a ledger *may* have held something.

For each earlier ledger that the database still has, the opening gives its size and its root hash. A size alone isn't enough, because a copy can grow back to the same size with other entries.

Under a new history number, a server opens the ledger of every owner it has before it takes any work.

## Confirmed later

The new ledger takes changes at once, but its entries aren't covered by a signed summary yet. First it waits, and then a confirmation entry records how far each earlier ledger of the family got. Until then the ledger is **not yet confirmed**, and the checking tool says so.

**What it waits for.** We propose that it waits for a [final round](02-names-and-checkpoints.md#witnesses) that lists the new ledger, and every earlier ledger of the family as closed. Without the new ledger in it, an old round from before the family's first ledger could pass, because it lists none of them. A ledger that lost entries in the restore counts as closed too, and its line keeps the old size and hash. More than half of the witnesses have then signed that state, so neither the server nor one witness decides it alone. The confirmation records, for each earlier ledger, the newest state that any answering witness holds.

**Names that the round doesn't list.** A name on the outside list may belong to a ledger that never opened, so it may have no line in the register. The new ledger doesn't wait for it. The confirmation records the name and says that the round had no line for it. The checking tool then shows it as ["not checked"](06-checking-tool.md#the-checks).

**The register** can't wait for a round, because it makes the rounds itself. It is confirmed in [another way](#if-the-register-is-restored).

**Why it waits.** Say a ledger had 1,000 entries, and the backup has 900. A checkpoint that covers all 1,000 may still be on its way to the witnesses. If the new ledger asked too early, they might say 950, and it would record a loss of 50 entries and not 100. The [model of the register](../../../models/README.md) found this.

**What it costs.** The ledger stays unconfirmed for at least one round, and longer if witnesses are away. Its entries have less protection from outside until then.

**What the model shows.** With this rule, what the confirmation records is never less than what a final round says, at the small sizes that were searched. The round may be one that became final itself, or one that a later final checkpoint covers.

**In the rounds until then,** the new ledger has a line that says ["not yet confirmed"](03-openings-and-register.md#the-registers-own-events), with a size of 0. So the round that it waits for can list it without vouching for its entries.

**A single ledger without a register** is confirmed the way [a register is](#if-the-register-is-restored), because the witnesses watch it directly. More than half of them answer, say what they hold of every earlier ledger of the family, and sign nothing more for those. No model covers this by itself.

**How long it may take** has no limit, and waiting isn't a failure. Witnesses can be away for honest reasons. The tool says since when the ledger has been waiting, and how many rounds were held since.

If witnesses hold a ledger that neither the database nor the list knows, the list has failed. The server signs nothing and alerts a person.

## Changes that are sent again

The server looks for the idempotency key in every ledger of the family that its database holds. If the key was lost with the gap, the change is saved as a new one. So a change may appear once in a lost part and once in a new ledger, and that isn't a repeat.

## Two servers at once

- **Different history numbers.** At least one of two ledgers that took changes names the other. It may be the older server's ledger that does so.
- **The same history number,** from a copied disk. A server compares the list with its database when it starts, when it adds an owner and before each checkpoint. A name with its own history number that it doesn't know was made by somebody else.
  - A server that is starting closes and takes a new history number.
  - A server that is working goes on with changes, opens no ledger, signs nothing and alerts a person. If it closed by itself, a forgotten copy could stop the right one.
- A copy after which no ledger was opened isn't found by its names. That is what the marks below are for. The witnesses' copies also show it if it lacks something that a checkpoint covers.

## Marks, to find a copied server

A mark is 16 random bytes. A server makes a new one when it starts, and then at least once a day. In this order:

1. Save the mark in its own database, and wait until it is safely on the disk.
2. Write the mark to the outside list, under the server's history number.
3. Read all the marks under that history number on the list.
4. Only then read the marks in its own database, and compare.

**A mark on the list that its own database doesn't know was made by somebody else.** The rules above for an unknown name then apply: a server that is starting closes and takes a new history number, and a working one signs nothing and alerts a person.

The order matters. If the mark went to the list first, a crash could leave the server not knowing its own mark. If two servers read before they write, each can miss the other. And if a server read its database before the list, a mark that another program saved there in between would look like a stranger's.

This also finds an older backup that was put back without a new history number, if a mark was made after that backup.

| Case | What happens |
| --- | --- |
| The list can't be reached when a server starts | It saves for the owners it has, and signs nothing until a check has worked. [More below](#when-the-list-cant-be-reached-at-the-start) |
| The list can't be reached while it works | It goes on saving. It signs nothing until a check has worked |
| Cleaning up in the database | Never while its history number is in use, and the tables we propose never allow it. Otherwise the server would take its own old marks for a stranger's |
| Cleaning up on the list | Never. A missing mark hides a copy, and an old copy can turn up late. A mark a day adds only tens of kilobytes a year |

A mark must never be taken for a ledger's name, so the list keeps the two apart. The checking tool reads only the names. A mark says nothing about any owner. It does show whoever runs the list when a server was working.

**What marks miss:**

- A copy that runs beside the real server is found only once both have finished a whole check that began after the copy was made. Until then both can take changes. Checking more often, such as before each round, makes that time shorter.
- A recent copy of the disk, put back in place of the server, knows every mark. Only something that has seen more, such as a witness or the host application's software on somebody's device, can show what is missing.

### When the list can't be reached at the start

The maintainer chose this rule: **save, but don't sign.**

- The server saves changes for the owners it already has. New owners wait, because a new ledger's name has to go on the list first.
- It holds no round and signs nothing until it has checked the whole list.
- The checking tool shows that stretch as "not checked" for copies. How the ledger records it is still [open](09-review.md#open).
- **After a known restore or takeover, the server waits for the list.** Every owner then needs a new ledger, and its name has to be on the list.
- **An operator can switch on a stricter rule,** under which the server doesn't start without the list.

**What it risks.** If a copy exists and both take changes while the list can't be reached, two entries can get the same number. Once the list is back and the copy is found, the copy's ledgers start again, and a person has to sort out the changes that only it took. An old copy can also accept a signature by a key that was [withdrawn](04-signing.md#whose-key-it-is) after the copy was made, because nobody has told it. The stricter rule avoids this. But then a restart while the list is down stops saving for every owner.

**Advice for operators:** keep the list on storage that goes on working when one machine is lost. That can be three machines that decide by majority, or a managed service that promises the same. They shouldn't all fail together, or share anything with the ledgers' database. Never put the list back from an older copy, because names and marks would be missing. Saligan can't tell whether an operator follows this.

### In version 0.1

Marks are checked when a server starts, when it adds an owner, and before each round. A server makes a new one when it starts and once a day. A host application that works without a connection for long isn't supported yet.

**No model covers the marks or the rule for starting yet.** Both need one before they are built. If it shows a problem, version 0.1 does without marks and says so.

## If the register is restored

The register is a ledger, so it closes and starts again by the same rules. Its contents come back from the witnesses' copies:

1. More than half of the witnesses answer, and each says what it holds.
2. The server takes the newest round that any of them holds, final or not, if both of the server's signatures on it are valid. A Saligan witness therefore keeps every signature line that it was given. If none of them has that round's contents, the server takes nothing and asks a person.
3. Otherwise, or if two rounds contradict each other, it takes nothing and asks a person. One stolen key is enough to make such a round, and going back to an older one without a word could hide a loss.

**When a person is asked,** there are two ways on:

- **Find what is missing.** If a round has only one of the server's two signatures, another witness, or the server's own copies, may have the other one. Once both are there and valid, step 2 goes on.
- **Leave it out.** The register then takes back the next newest round that has both signatures. Its [confirmation](03-openings-and-register.md#the-confirmation) records what was left out, for good. Saligan never picks this by itself, and the tool always shows it.

A witness that has answered signs nothing more for the old register, so that a round that was left out can't become final later. What was taken back is final once a round of the new register is.

The new register then saves its own confirmation entry, which says what it took back. Until then it holds no round and signs nothing. It doesn't have to wait for anything more, because the witnesses that answered no longer sign for the old one.

**Why not only final rounds?** The server can't always tell which those are. With three witnesses, say 1 and 2 hold the last round, so it is final. If 1 and 3 answer, the server sees it at only one. It would drop it, and forget every ledger that it was the first to list.

The [model of the register](../../../models/README.md) found this case. It doesn't cover the server's two signatures. [One call](11-witness-calls.md#closing-an-old-register) asks a witness what it holds and closes the old register. A standard witness doesn't have it, so it can't count here.

What the register recorded after the round that it took back may be lost:

- **Newly registered ledgers.** Their names are on the outside list, so they are found there and registered again. That needs the owner, and the list doesn't say who it is. If the database has lost that too, the server doesn't guess. It alerts a person, who finds the owner in records that the restore didn't touch. Until then the ledger stays unregistered. The next part proposes a way.
- **A new version of the signing policy.** No ledger follows it yet, because a ledger may adopt a version only once a final round covers it. It has to be recorded again, with its approvals.

Owners need new receipts, because a number in the old register means nothing in the new one.

## Whose ledger it was

A restore can take the database back to before an owner's first ledger. The owner then gets a new family, and nothing in it mentions the lost one. The [model of the register](../../../models/README.md) reaches this case, and no rule in it helps.

**So each name on the outside list gets an owner's code beside it.** The code is HMAC-SHA-256 over `saligan/owner-code/v1`, a zero byte and the owner's private id. It is keyed with 32 random bytes, the *owner key*. The host application keeps that key outside the database, with the keys that sign checkpoints.

Before a server makes a new family for an owner, it computes the code and looks for it on the list. If it's there, the owner already has a family, and the new ledger joins it.

- **Whoever runs the list learns no owner** without the owner key. They already see which ledgers belong to one family, because the names show it.
- **Whoever has both the key and the list can test a guess,** such as a customer's number. So when an owner has to be forgotten, the host application deletes the code from the list, and the name stays.
- **The owner's private id has to stay the same after a restore.** If the restored database makes a new id for the owner, the code doesn't match, and the lost family isn't found. So the host application takes the id from somewhere that the restore doesn't touch, or keeps it there.
- **If the owner key is lost,** the codes are useless, and it's as if they had never been there.
- It doesn't change any entry, so it can be added later. No model covers it yet.

## What shows afterwards

- The gap shows where a final round covers more than the database reached, or something else than it holds. A round that isn't final shows it too, but fewer witnesses stand behind it.
- The ledger shows that something may be missing. It never shows how much was lost after the last round that a witness holds.
- Old entries that are still there can be checked against the last checkpoint that ends before the database does.
