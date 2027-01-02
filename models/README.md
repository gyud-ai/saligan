# TLA+ models

These models check Saligan's rules before they are built. There are five:

| Model | What it asks |
| --- | --- |
| [Register.tla](#the-register-in-everyday-trouble) | Do the register and its ledgers stay in step through crashes, outages and restores? |
| [Repair.tla](#one-ledger-that-fails) | Can one failed ledger start again, and be repaired, while the others go on? |
| [Lies.tla](#a-server-or-a-witness-that-lies) | What can a server or a witness that lies get away with? |
| [Keys.tla](#a-change-of-the-servers-keys) | Does a change of the server's keys leave anyone behind, or let a thief in? |
| [Policy.tla](#when-new-signing-rules-must-take-effect) | When can we say that a ledger is late in adopting new signing rules? |

They are separate. No model puts a liar, a change of keys and a crash together, and the repair of one ledger isn't combined with a restart of everything.

**A model describes a design. No code has been compared with it, because the code for these rules isn't written yet.** A clean search means that nothing failed in the model, at the sizes given here, and nothing more. The design itself is still a proposal.

## The register in everyday trouble

One small extra ledger, the register, lists all the others, and witnesses keep copies of it. `Register.tla` asks whether the register and its ledgers stay in step when servers stop, parts can't be reached, and databases are restored from an older copy. The register and the ledgers can share one database or have one each.

| It covers | It doesn't cover |
| --- | --- |
| New ledgers, saving, and rounds that read the ledgers one after another | A server or witness that lies, which has [its own model](#a-server-or-a-witness-that-lies) |
| A stop at any point, and a checkpoint that arrives late or never | Two copies of a server that run at the same time, and server marks |
| A restore of either database, and an old copy that nobody knows was put back | Signing policies and a change of keys, which have their own models below |
| New ledgers and a new register after a restore | Changes that are sent again, and an outside list that loses names |
| One ledger that no longer contains what it had | Hashes and signatures, which are taken to work |
| A restart that takes back the newest round that any answering witness holds, when more than half of three answer | The server's two signatures, and stopping to ask a person if one is missing or two rounds contradict each other |
| | Whether anything ever finishes, and how fast |

The top of the file says what it assumes and what it simplifies.

### What it promises

| Promise | In plain words |
| --- | --- |
| NoneMissing | Every ledger that took a change is on the outside list or in the register |
| NumbersStay | In one register, a number always means the same ledger, and every round lists every number |
| LinesOnlyGrow | In rounds that count, a ledger's line never shrinks, never changes what it said and never goes away, even after the register starts again |
| LossShows | If a family goes on after a restore, its openings and the rounds together show what a round covered and the restore lost |
| RecordedIsLast | What a new ledger recorded as the last line of an earlier one stays the last |
| LastLineKnown | With any one witness gone, another still has the contents of every checkpoint that counts |
| OpenIsChecked | A line that says "open" isn't from a ledger that failed the comparison |
| OneBadOnly | One ledger that fails doesn't hold up the round |
| SavingNeverWaits | An open ledger takes changes without the register |
| OwnersGoOn | After a restore, an owner who had a ledger doesn't wait for the register |
| NewHasNumber | A new owner's ledger has its number before it opens |
| RoundsListAll | If a round could read any ledger, it lists every ledger in use |
| SignsWhatFits | The server never signs against a checkpoint that counts already |

LossShows and RecordedIsLast promise nothing while an old copy that nobody knows of is in use.

"Counts" means that enough witnesses hold a checkpoint or a later one of the same register. That is a little wider than a final round, which needs enough witnesses on its own checkpoint.

### What it found

**Two promises broke in the first version of the design.** In the model, one more rule each keeps them, and the proposed design now has both.

| What goes wrong | The rule that helps |
| --- | --- |
| **A new ledger records the last line too early.** After a restore it asks the witnesses for the last line of the ledger before it. A round that was already signed can reach more witnesses later, and say more. The new ledger alone then shows too small a loss. Someone who compares it with all the rounds still sees the whole loss | `WaitClosed`: the last lines are recorded only once a round that counts shows the earlier ledgers as closed |
| **A ledger that failed looks like a quiet one.** Its line stays as it was, but a line can only say open, closed or not heard from | `MarkFrozen`: a fourth state says that the ledger failed the comparison |

**A majority on that round is enough in the model.** More than half of the witnesses must hold the round that shows the earlier ledgers as closed, or a later one. A rule that asks for that round itself to be final is stricter, so it can't break these promises either. An earlier ledger that the round has no line for isn't waited for. So the round must also list the new ledger (`ListsNew`). Otherwise an old round, from before the earlier ledger had a number, would pass, and RecordedIsLast breaks.

- **Answers alone aren't enough.** If more than half of the witnesses answer, but no such round is needed, RecordedIsLast breaks.
- **A round that was signed earlier can still show more,** and one witness may hold it. But it never comes to count, because the witnesses that answered a new register refuse it. Without `FenceOld`, it can. Someone who checks should therefore also compare rounds that aren't final.
- **Either source works.** The new ledger may record the newest lines that the answering witnesses hold, or only what that round says. The searches allow both.

**One rule turned out to be needed when a register is restored.** The proposed design has it now: a witness that answered the new register accepts nothing more from the old one (`FenceOld`). Without it, a late checkpoint of the old register can come to count after all, and say more about a ledger than the new register does. The public witness protocol has no such rule, and how a witness learns that two registers belong together isn't settled.

**What a restart should take from the witnesses.** A round is final once enough witnesses hold it. It may seem safer for a new register to use only final rounds, but in the model that breaks LinesOnlyGrow, even with `FenceOld`:

- **If the witnesses that answer must show that a round is final,** a final round can be lost. Say witnesses 1 and 2 hold it, and 1 and 3 answer. Only one of them has it, so it looks unfinished.
- **If a witness could prove that a round is final,** one that isn't final yet is skipped. It can then reach another witness, become final after all, and contradict the new register.

So a restart uses the newest checkpoint that any of the answering witnesses holds, final or not, as the proposed design says. The setting `Use` switches between the three.

Two more things came up:

- **A ledger that isn't confirmed yet needs a line too.** Every round lists every number, but a ledger that isn't confirmed shouldn't be in a signed summary. The model gives it a line that says "waiting", with its old size.
- **A restored database can forget an owner.** If the copy is older than that owner's first ledger, the owner's next ledger gets a new family, and nothing in it mentions the lost one. Only the register's line still shows that there was a ledger. The model reaches this case, and no rule here solves it.

## One ledger that fails

`Register.tla` starts every ledger again after trouble. `Repair.tla` asks whether it is enough to replace only the ledger that failed, and to repair the old one later. This is a proposal, and the design doesn't say it yet. The repair isn't meant for version 0.1.

Part of the database quietly goes back to an older state, or loses entries. That can touch several ledgers at once, and can happen twice. The next round finds a ledger that no longer fits its last line, and marks it as failed. Then:

1. That ledger closes, and another takes its place. The others go on.
2. The server checks each of the others again, from its entries.
3. Each ledger gets an **uncertain stretch**: numbers that may have belonged to other entries, which are gone.
4. The failed ledger may be repaired in a separate copy, if that copy matches every round. The damaged original stays.

A server has only the hashes that the rounds saved. So it can't tell at which entry a ledger leaves its last line, only which rounds the entries still fit. The model is limited in the same way.

| It covers | It doesn't cover |
| --- | --- |
| Several ledgers that fail together or one after another, also during the check in step 2 | Damage to the register, to a closed ledger or to a repaired copy |
| A replacement that fails too | A restart of everything, before or after a repair |
| Entries that are gone while their saved hashes are still there | Servers or witnesses that lie, copied servers, and the outside list |
| A repair from any state that the ledger had, before or after the damage | A repair put together from several copies |
| Changes that are sent again, before and after a repair, and what the host application then does | A host application whose key and work aren't saved together |
| Changes with several events that share an idempotency key | Who opens the next ledger, so also when the server stops and waits for a person |
| Contents that were deleted, before and after a repair | Contents that stay in the damaged original, or that the damage brings back in a ledger in use |
| | Keys that were deleted, and a repair that is an entry of its own, which later damage could take away |

Every round counts as final here, and the register is never damaged.

| Promise | In plain words |
| --- | --- |
| LinesOnlyGrow | A ledger's line never shrinks and never changes what it said |
| FailureOnRecord | Every ledger that closed has a round that says it failed |
| OthersGoOn | A ledger stops only because a round marked it as failed |
| LossShows | If the failed ledger lacks something that a round covers, the next ledger's opening shows it |
| RecordedIsLast | What the new ledger recorded as the old one's last line stays the last |
| FoundTogether | Once the others are checked, none of them is behind the failure round's line or has entries or parts of a change missing without being marked, unless it was damaged later |
| CheckFinds | A ledger that passes that check holds what its newest line and its saved hashes say |
| LossIsNamed | Once the damage is found in one ledger, every entry that it took from any ledger is covered by a round or lies in an uncertain stretch |
| LeftIsNamed | So does every entry that only the damaged original has |
| RepairIsProven | A repaired copy holds exactly what the rounds covered |
| CountedOnce | No event of a change is counted twice |
| AnswerIsTrue | If the server says that a change was saved already, all its events count |
| NewIsUnknown | The server never calls a change new while one of its ledgers still has an entry of it |
| WorkOnce | When a change is sent again, the host application doesn't do its work a second time |
| WorkIsThere | After a change was sent again, its work is there |
| DeletedStaysGone | A repaired copy never has the contents of a change that was deleted |

**With exact enough rules, replacing only the failed ledger broke no promise. The plan alone did.** Each rule below was missing from the plan, or the plan said something narrower. Without it, a promise breaks.

**The uncertain stretch**

- **It has no last number** (`OpenEnd`). The plan ended it at the last entry that the failure round covers. But say a ledger had entries 1 to 5, and the last round covered 3. The damage takes 4 and 5, and nothing new is saved before the failure round. That round covers 3 again, so the stretch would be empty, and a later entry would take number 4. Instead, each ledger's stretch is every number after its start that was given out before the failure round.
- **It begins at the last full round** (`From`), which is a round that read every entry. The plan began it at the round before the failure. But a round that trusts saved hashes can pass a ledger whose entries are gone. Then the damage is older than the last round. Starting earlier only when the failed ledger shows missing entries isn't enough either, because a second damage can hide the signs of the first.
- **In the failed ledger, it begins at the newest round that the entries still fit** (`NameBranch`). That can be earlier than where they really leave the last line, but never later, so the stretch may be longer than needed and still misses nothing. That ledger went on after the damage, so new changes may have numbers that a round already gave to others. But it never begins later than the last full round (`StartEarly`), because that ledger may have been damaged once before, unnoticed.

**The check of the other ledgers**

- **It compares with the newest line,** and not with the one before the failure (`CheckNewest`).
- **It compares the entries with the saved hashes too** (`CheckSaved`). Otherwise an entry that is missing after the last line isn't noticed.
- **It looks for changes that lack some of their events** (`CheckWhole`), and so does a full round. Damage can cut a change in half, and what is left can still fit every hash.
- **An opening says what the entries still give, up to the first that is missing,** and not what the saved hashes say (`ReachEntries`). Otherwise it can hide the loss.

**The repair**

- **It ends at the last line** (`CutAtLine`). A copy may hold more, but no round shows that the rest is real.
- **It names the changes that were saved again in the meantime** (`NameRepeats`), so that they count once. If another repair already named the entry in this copy, it names none for it (`NameOnce`). Otherwise two repairs for the same owner can name each other's entry, and the change counts nowhere.
- **In a failed ledger, only entries up to the newest round that they still fit count as saved** (`ProvenOnly`). Otherwise a change that is sent again is refused, because the damaged original has it, and then it isn't in the repaired copy.
- **It follows the host application's own list of deletions** (`DeletedList`). The damage can take the record of a deletion too.
- **A deletion reaches every entry with the same idempotency key** (`DeleteByKey`), also in the repaired copy and after the repair (`DeleteReaches`). Otherwise a change that was saved twice and deleted once comes back with the repair. If the key was deleted as well, this can't work, and the model leaves that out.

**A change that is sent again**

- **A change counts only if all its events are there** (`WholeOnly`). Half a change doesn't count as saved, and is saved again as a whole.
- **An entry that is there but doesn't count gets its own answer** (`SayUnproven`): recorded before, without proof. Otherwise the server calls the change new, although it still has an entry of it. The change is saved again either way.
- **That answer isn't enough for the host application** (`HostChecks`). If it goes by the answers alone, two things go wrong:
  - The damage took the entry, but not the host application's own data. The server can only say that the change is new, and the work is done twice.
  - The damage took the host application's own data, but not the entry. The server says that the change was recorded, and the work stays undone.

So the host application keeps the idempotency key with its own data, in the same transaction, and looks there before it does the work, whatever the server answers. With these two rules, NewIsUnknown, WorkOnce and WorkIsThere hold almost by definition. What the model shows is that they fail without them. It assumes that the damage takes the key and the work together, or neither.

**What it can't do**

- **Nothing says which entries of an uncertain stretch are wrong.** Another ledger can lose entries that no round covers, use their numbers again, and look sound (`CaseNumberUsedAgain`). Only the stretch says so.
- **Some damage is never found.** If no ledger falls behind its last line and no entry is visibly missing, every ledger fits, and nothing is named (`CaseNeverFound`).
- **The stretch is as long as the time since the last full round.** Without full rounds, it starts at each ledger's first entry.

## A server or a witness that lies

`Lies.tla` gives a liar one or both of the server's keys. With both, the liar stands for a server that lies itself. Other liars are witnesses. The checking tool gets an export that may be made up, and copies from more than half of the witnesses.

| It covers | It doesn't cover |
| --- | --- |
| Two histories shown to different witnesses | Contents that never reach the witnesses |
| A ledger that loses or changes entries between rounds | More than one ledger, openings and confirmations |
| A false checkpoint signed with one stolen key | What happens after a person was asked |
| One restore, in which a witness may lie | A second restore, and one that is interrupted |
| Every export that the sizes allow | Hashes and signatures, which are taken to work |

| Promise | In plain words |
| --- | --- |
| OneHistory | Two histories that contradict each other never both become final |
| NoFalseFinal | With one key stolen, only what the real server signed becomes final |
| ChangesShow | If the tool passes an export, it has every round and entry that a final checkpoint covered |
| NoFalseAlarm | A witness that lies can't make an honest server look guilty while no key is stolen |
| TakenIsReal | With one key stolen, a restore takes back only what the real server signed |
| RestoreKeepsFinal | A restore takes back every final round. With both keys stolen, this isn't promised |

**The table of witnesses in the design held at the sizes searched.** With three witnesses, one that lies lets two histories become final, or hides a final round in a restore. Four can have one that lies, and so can six. Five can't, because three of them are already more than half.

**These rules turned out to be needed:**

- **The tool has to compare a ledger with every round,** not only with the last. A register can say in a later round that a ledger shrank. Witnesses sign that, because they don't look at the ledgers, and it can become final.
- **The tool has to get copies from more than half of the witnesses.** An export alone can leave out the latest rounds.
- **A restore has to stop if the newest round has only one of the server's two signatures.** Otherwise a false round takes the place of a real one.

**One stolen key is still enough to cause trouble.** A witness needs only one valid signature, as the public protocol says. So a thief can make honest witnesses sign a false checkpoint, and they then refuse the real ones. Nothing false becomes final, but nothing real may either, until a person steps in. The design describes that, and no model covers it.

## A change of the server's keys

`Keys.tla` changes the server's pair of keys once or twice while some witnesses are away. A liar may have single keys, or find a whole old pair after the change.

| It covers | It doesn't cover |
| --- | --- |
| Requests that arrive late or never, with all signatures or only one | A pair that is stolen before the change |
| A witness that signs with the old pair and never gets the entry that names the new one | A restore during a change |
| A witness that is away for two changes | A witness that only follows the standard, and is changed by hand |
| One witness of four that says it moved, and didn't | Whether anything ever finishes |

| Promise | In plain words |
| --- | --- |
| CanCatchUp | No honest witness needs to have its keys changed by hand, unless a liar fooled it |
| ToolCanFollow | For every change, the server still has a final checkpoint with all four signatures |
| CanSign | While its pair exists, a witness can check every new checkpoint |
| EnoughGoOn | When an old pair is destroyed, enough witnesses already use the new one |
| NoForeignKeys | Without a whole pair, a thief can't make a witness trust other keys |
| NoFalseFinal | A false checkpoint never becomes final, also if the old pair turns up after the change |

**The proposed design has a gap here.** The server keeps the first final checkpoint with all four signatures, for witnesses that were away. But a witness may already have signed a later one with the old pair, without getting the entry. The first one is then too old for it, and the signatures that it misses on the later one may be gone with the old pair.

**What helps in the model:** the server also keeps the last checkpoint that has all four signatures (`KeepLast`). That one is never older than what such a witness signed. It may not be final, so the server still needs the first final one too, for the checking tool (`KeepFinal`).

**One rule wasn't shown to be needed.** The design changes keys one change at a time. Two changes that overlap broke no promise either, if every pair that still exists signs.

## When new signing rules must take effect

A ledger may adopt new rules once the server knows that a round that covers them is final. An auditor sees later which rounds are final, but not when the server knew. So the checking tool counts final rounds. `Policy.tla` asks how many it takes before "late" is fair.

| It covers | It doesn't cover |
| --- | --- |
| Requests and answers that are lost, late or repeated, and old rounds that become final late | A server that hides what it knows |
| Witnesses that can't be reached for a while | A ledger that can't reach the register |
| A register that is restored, and forgets what it knew to be final | A restore that loses the new rules |
| One witness of four that lies | Several new versions at once |

| Promise | In plain words |
| --- | --- |
| NeverUnfair | When the deadline round was held, the server already knew that it could adopt |
| CountGoesOn | A restore doesn't start the count again |
| LostStaysLost | A round that a restore left out never becomes final |

**With three or four witnesses, the deadline is the fourth final round that covers the new rules.** With three witnesses, the third is too early. Each of three rounds can be final while the server knows that of none, because the last answers haven't arrived yet.

**More witnesses can need a later deadline.** With five, the fourth round is too early too. We think the number is all witnesses, less a majority, plus three: four for three or four witnesses, and five for five or six. We worked that out by hand. Complete searches confirm that the fourth round is enough for three and for four witnesses, and the fifth for five. Nothing is searched for six.

This uses a rule of the public protocol: a request has to name the witness's last checkpoint (`NamesLast`). It also needs the server to ask for signatures on its newest round only (`NewestOnly`), and never to guess what a witness signed: a request names only a checkpoint that the server learned from that witness. A guess can be right, and then a witness could sign round after round while every answer is lost. This last rule is built into the model and has no switch.

**A restore needs two more rules,** because the new register forgets what the old one knew:

- **It holds no second round before it knows that its first is final** (`WaitFirst`).
- **Its first round is never the deadline** (`SkipFirst`). It does count toward the number.

**A witness that lies needs one more signature.** It can sign, keep quiet about it, and show the signature to the auditor later. So for this count, a round needs one signature more than usual for each witness that may lie (`Sure`). With four witnesses that is all four. If one is away for long, the count doesn't go on.

**What this leaves open.** A server that is restored after every single round never reaches a deadline. The rounds show that it happened, and the model doesn't say what the tool should make of it.

None of this needs the rounds to carry witnesses' signatures, and the count doesn't compare clocks.

## How to run it

You need Java 11 or newer and `tla2tools.jar`, which the [TLA+ project](https://github.com/tlaplus/tlaplus/releases) publishes.

```bash
TLA2TOOLS_JAR=<path to tla2tools.jar> ./check.sh
```

`./check.sh quick` leaves out the searches through every state, which take longest. The one with five witnesses took 17 hours on one core. `MODELS="Lies Keys"` runs only those models. [runs.txt](runs.txt) lists every run.

## Results

Checked with TLC 2.19 and Java 27 on an Apple silicon Mac, on 1 and 2 January 2027.

### Register

In every search there were three witnesses, of which two must hold a checkpoint and two must answer.

**Every state of each setup below was searched, and no promise broke.** All of them have `WaitClosed` and `MarkFrozen`, except the last two.

| Setup | Databases | Size | Different states |
| --- | --- | --- | --- |
| One owner | Two | 4 entries, 3 ledger names, 2 rounds, 1 restore that may go unnoticed | 272,929 |
| One owner | One | The same | 491,439 |
| Two owners | Two | 3 entries, 2 ledger names, 2 rounds, 1 restore | 3,990,226 |
| Two owners | One | 3 entries, 3 ledger names, 1 round, 1 restore | 641,792 |
| One owner, two restores | Two | 3 entries, 3 ledger names, 2 rounds | 7,952,681 |
| One owner, two restores | One | 3 entries, 3 ledger names, 1 round | 1,609,785 |
| One owner, two restores | One | 2 entries, 3 ledger names, 2 rounds | 17,234,381 |
| One owner, without `WaitClosed` and `MarkFrozen` | Two | As in the first line | 296,517 |
| One owner, without `WaitClosed` and `MarkFrozen` | One | As in the first line | 604,331 |

The last two searched only the promises that hold without those rules: all but RecordedIsLast and OpenIsChecked.

**Each rule was switched off,** and a promise broke each time. That shows that the model can fail. [runs.txt](runs.txt) says which promise belongs to which rule.

**Each of the 12 cases that matter was reached,** such as a restore in the middle of a round, a register that forgot a ledger that is still in use, and a ledger that grew back to the same size with other entries.

**Larger sizes aren't shown to be safe.** A search with two restores in one database, 3 entries and 2 rounds was too large to finish, and was stopped. Two owners were searched with one restore only. Nothing was searched with more than three witnesses.

### Repair

**Every state of each setup below was searched, and no promise broke.** All rules were on. "Damage" is how often part of the database goes back or loses entries.

| Owners | Entries | Ledgers | Rounds | Damage | Deletions | Host application's data | Different states |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 3 | 3 | 5 | 2 | 1 | No | 3,991,474 |
| 1 | 4 | 3 | 5 | 2 | 1 | No | 50,724,019 |
| 1 | 4 | 3 | 5 | 2 | None | Yes | 62,009,213 |
| 2 | 4 | 3 | 3 | 1 | 1 | No | 3,550,352 |
| 2 | 3 | 4 | 3 | 2 | 1 | No | 5,415,086 |
| 2 | 3 | 3 | 3 | 2 | None | Yes | 7,970,356 |
| 2 | 5 | 3 | 3 | 1 | None | No | 11,122,534 |
| 2 | 4 | 4 | 3 | 2 | None | No | 56,635,608 |
| 3 | 4 | 5 | 3 | 1 | None | No | 19,402,435 |
| 3 | 3 | 5 | 3 | 2 | None | No | 22,055,785 |

Entries, ledgers and the rest are the most that a search allows. A ledger that takes another's place counts as one more. A change has one or two events.

**Each rule was switched off,** and a promise broke each time. So did the two other starts of the uncertain stretch. [runs.txt](runs.txt) says which promise belongs to which rule. `StartEarly` and `NameOnce` were added late, because the first searches of the larger setups broke a promise without them.

**Each of the 12 cases that matter was reached,** such as damage during the check of the other ledgers, a replacement that fails too, and two repairs for one owner.

**Larger sizes aren't shown to be safe.** Two of the gaps showed only in the larger setups, so others may still be hidden. Deletions were searched with two owners at the most, and two deletions never. No setup follows the host application's own data and deletions together.

### Lies, Keys and Policy

**Every state of each setup below was searched, and no promise broke.** "3, 2 sign" means three witnesses, of which two must sign.

| Model | Witnesses | Setup | Different states |
| --- | --- | --- | --- |
| Lies | 3, 2 sign | No key stolen | 320 |
| Lies | 3, 2 sign | One key stolen | 48,268 |
| Lies | 3, 2 sign | Both keys stolen | 81,466 |
| Lies | 4, 3 sign, one lies | One key stolen | 49,199 |
| Lies | 4, 3 sign, one lies | Both keys stolen | 100,165 |
| Lies | 6, 4 sign, one lies | Both keys stolen | 2,772,880 |
| Keys | 3, 2 sign | One change, 3 entries | 28,516 |
| Keys | 3, 2 sign | One change, 3 entries, and the old pair turns up later | 32,186 |
| Keys | 4, 3 sign, one lies | One change, 3 entries | 28,516 |
| Keys | 3, 2 sign | One change, 4 entries, one key stolen | 2,619,022 |
| Keys | 3, 2 sign | Two changes, 4 entries | 744,671 |
| Keys | 3, 2 sign | Two changes that may overlap, 4 entries | 2,336,895 |
| Keys | 3, 2 sign | Two changes, 4 entries, one key of each kind stolen from two pairs | 5,581,264 |
| Policy | 3, 2 sign | 6 rounds | 3,077,591 |
| Policy | 4, 3 sign | 5 rounds | 6,018,768 |
| Policy | 4, 3 sign, one lies | 5 rounds, and all four signatures to count | 201,252 |
| Policy | 5, 3 sign | 5 rounds, and the fifth is the deadline | 128,138,506 |
| Policy | 3, 2 sign | 5 rounds, 1 restore | 11,339,761 |
| Policy | 3, 2 sign | 4 rounds, 2 restores | 6,483,544 |

Every search in Lies had at most two rounds, one ledger with up to two entries, and one restore.

**Each rule was switched off,** and a promise broke each time, except for the one about overlapping changes of keys. **Each of the 14 cases that matter was reached,** such as a witness that missed two changes, and a deadline after a restore.

**Larger sizes aren't shown to be safe.** A search of Policy with two restores and 5 rounds was too large, and was stopped. With five witnesses, every state was searched for 5 rounds, without a restore and without a witness that lies. The fifth round was late enough there. Nothing is shown for more rounds, more restores and more witnesses than the table lists.
