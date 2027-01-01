# TLA+ models

These models check Saligan's rules before they are built. So far there is one, `Register.tla`.

**A model describes a design. No code has been compared with it, because there is none yet.** A clean search means that nothing failed in the model, at the sizes given here, and nothing more. The design itself is still a proposal.

## The register in everyday trouble

One small extra ledger, the register, lists all the others, and witnesses keep copies of it. `Register.tla` asks whether the register and its ledgers stay in step when servers stop, parts can't be reached, and databases are restored from an older copy. The register and the ledgers can share one database or have one each.

| It covers | It doesn't cover |
| --- | --- |
| New ledgers, saving, and rounds that read the ledgers one after another | A server or witness that lies |
| A stop at any point, and a checkpoint that arrives late or never | Two copies of a server that run at the same time, and server marks |
| A restore of either database, and an old copy that nobody knows was put back | Signing policies, and a change of keys |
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

## How to run it

You need Java 11 or newer and `tla2tools.jar`, which the [TLA+ project](https://github.com/tlaplus/tlaplus/releases) publishes.

```bash
TLA2TOOLS_JAR=<path to tla2tools.jar> ./check.sh
```

`./check.sh quick` leaves out the searches through every state, which take longest. [runs.txt](runs.txt) lists every run.

## Results

Checked with TLC 2.19 and Java 27 on an Apple silicon Mac, on 1 January 2027. In every search there were three witnesses, of which two must hold a checkpoint and two must answer.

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
