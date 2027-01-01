------------------------------ MODULE Register ------------------------------
(*
The register and the ledgers it lists, through stops, outages and restores. Everyone is honest here.

The register is one extra ledger. It gives every ledger a number, and in each round it lists all of
them with their size and hash. Witnesses sign and keep the register, with its contents. A database that
was restored closes what it held, and new ledgers start. A family is all the ledgers that one owner had.

What it assumes about the host application:
 - Names are kept on a list outside the databases. No restore touches it, and it loses nothing.
 - The history number of a database changes after every restore that somebody knows of.

Simplified:
 - Saving a change with its entry is one step. So is reading one ledger for a round.
 - A hash of a ledger is the entries it covers, in order. Hashes and signatures are taken to work.
 - Random names never repeat. The `owner` in a name is for the promises only. No rule reads it.
 - A signed checkpoint reaches each witness at any time, or never. So witnesses that can't be reached,
   and a server that stops between two steps, are runs in which the next step doesn't happen.
 - Asking witnesses and acting on the answers is one step.
 - A register that was restored and has not started again stands for one that can't be reached.

Not covered: servers or witnesses that lie, copied servers that run at the same time, server marks,
the server's two signatures on a checkpoint, signing policies, changes that are sent again, an outside
list that loses names, a change of keys, and whether anything ever finishes.
*)
EXTENDS Naturals, Sequences, FiniteSets, TLC

CONSTANTS
    None, Owners, Witnesses,
    Keepers,        \* witnesses that keep the register's contents, and not only its hash
    Shared,         \* the register and the ledgers are in one database; off: in two
    Need,           \* witnesses that must hold a checkpoint before it counts
    Ask,            \* witnesses that must answer before the server goes on
    Use,            \* what a restart takes from those witnesses: "any" checkpoint that one of them holds,
                    \* only one "shown" to be final, because Need of them hold it, or only one that is
                    \* "final", as if each of them could prove that
    MaxEntries, MaxNames, MaxRounds, MaxBack, MaxSilent, MaxCopies,
    \* Rules in the design:
    WriteFirst,     \* a name goes on the outside list before its ledger opens
    RegisterFirst,  \* a new owner's ledger has its number before it opens
    LateAllowed,    \* an owner who had a ledger may go on before the new one has its number
    RegisterAll,    \* before a round ends, every ledger in use gets its number
    FullName,       \* a number is read only together with the register's name
    ListAll,        \* a round lists every ledger; off: it may leave out those that didn't change
    CompareLine,    \* a ledger is compared with its last line before the line is replaced
    LineHash,       \* that comparison uses the hash; off: only the size
    ReachHash,      \* an opening gives the hash of what the database still has; off: only the size
    FreezeOne,      \* a ledger that fails the comparison holds up nobody else
    RecoverFirst,   \* a new register asks the witnesses for the last lines before its first round
    CopyLast,       \* a ledger that starts after a restore records the last lines of the earlier ones
    ContentsCount,  \* only witnesses that keep the contents count
    SaveAlone,      \* saving doesn't need the register
    CheckOutside,   \* the server compares with the witnesses before it signs
    FenceOld,       \* a witness that answered a new register accepts nothing more from earlier ones
    \* Rules that were added because of this model:
    MarkFrozen,     \* a line that failed the comparison says so; off: it looks like a quiet ledger's
    WaitClosed,     \* the last lines are recorded only once a round that counts shows the earlier
                    \* ledgers as closed
    ListsNew        \* that round also lists the new ledger, so it isn't from before the earlier ones

VARIABLES
    db,       \* the ledgers' database: [chain: each owner's ledgers, pend: names not opened yet, live: owners with an open ledger]
    reg,      \* the register's database: [name, base: last lines recovered or None, hint: lines its own copy had, log]
    copyL, copyR,     \* an earlier copy of each
    copies,           \* how many copies were made
    list,             \* the outside list
    closedL, closedR, \* restored, and not started again yet
    silentL, silentR, \* ghost: an old copy took its place and nobody knows
    gather,           \* in memory: the lines read so far for the next round
    frozen,           \* ledgers that failed the comparison
    alarm,            \* the register's server refused to sign
    signed,           \* every checkpoint of the register ever signed
    held,             \* for each witness, the last checkpoint it accepted of each register
    fence,            \* for each witness, the oldest register it still accepts
    made, regs, nextId, rounds, back, silents

vars == <<db, reg, copyL, copyR, copies, list, closedL, closedR, silentL, silentR, gather, frozen, alarm,
          signed, held, fence, made, regs, nextId, rounds, back, silents>>
ledgerVars == <<db, list, made, nextId>>
registerVars == <<reg, gather, frozen, alarm, signed, rounds, regs>>
witnessVars == <<held, fence>>
restoreVars == <<copyL, copyR, copies, closedL, closedR, silentL, silentR, back, silents>>

Range(s) == {s[i] : i \in 1..Len(s)}
Prefix(a, b) == Len(a) <= Len(b) /\ SubSeq(b, 1, Len(a)) = a

-----------------------------------------------------------------------------
\* Ledgers. An entry is [k: "open", "change" or "confirm", id, ...].
Ids(l) == [i \in 1..Len(l.entries) |-> l.entries[i].id]
Last(s) == s[Len(s)]
Ledgers(o) == Range(db.chain[o])
Everything == UNION {Ledgers(o) : o \in Owners}
Current(o) == Last(db.chain[o])
LiveNames == {Current(o).name : o \in db.live}
Waiting == {db.pend[o] : o \in Owners} \ {None}
Opening(l) == l.entries[1]
Earlier(l) == Opening(l).named \cup {r.name : r \in Opening(l).reach}
ConfirmOf(l) == {e \in Range(l.entries) : e.k = "confirm"}
IsConfirmed(l) == Earlier(l) = {} \/ ConfirmOf(l) # {}

\* The register. An entry of its log is [k: "ledger", name] or [k: "round", lines]. A line is [ids, st].
IsLedger(e) == e.k = "ledger"
Numbered(log) == LET s == SelectSeq(log, IsLedger) IN [i \in 1..Len(s) |-> s[i].name]
NamesIn(r) == Range(Numbered(r.log))
RoundsIn(log) == {i \in 1..Len(log) : log[i].k = "round"}
LastRound(log) == IF RoundsIn(log) = {} THEN <<>>
                  ELSE log[CHOOSE i \in RoundsIn(log) : \A j \in RoundsIn(log) : j <= i].lines
BaseOf(r) == IF r.base = None THEN r.hint ELSE r.base
\* The last line for each ledger that the register knows: [name, ids, st].
LastLines(r) ==
    LET names == Numbered(r.log) lines == LastRound(r.log) base == r.base
        inRound == {[name |-> names[i], ids |-> lines[i].ids, st |-> lines[i].st] : i \in 1..Len(lines)}
    IN inRound \cup (IF base = None THEN {} ELSE {b \in base : \A x \in inRound : x.name # b.name})
LastIds(r, n) == LET found == {x \in LastLines(r) : x.name = n} IN
    IF found = {} THEN <<>> ELSE (CHOOSE x \in found : TRUE).ids

\* A checkpoint is the register as it was. One extends another if it only grew.
Checkpoint == [name |-> reg.name, base |-> reg.base, log |-> reg.log]
Extends(new, old) == new.name = old.name /\ new.base = old.base /\ Prefix(old.log, new.log)
Counting == IF ContentsCount THEN Keepers ELSE Witnesses
Holds(w, c) == \E h \in held[w] : Extends(h, c)
Counts(c) == Cardinality({w \in Counting : Holds(w, c)}) >= Need
Counted == {c \in signed : Counts(c)}
Quorums == {A \in SUBSET Counting : Cardinality(A) = Ask}
\* The checkpoints that a restart may use, when the witnesses in A answer.
Usable(A) == LET all == UNION {held[w] : w \in A \cap Keepers}
                 older == {c \in signed : \E h \in all : Extends(h, c)} IN
    CASE Use = "any" -> all
      [] Use = "shown" -> {c \in older : Cardinality({w \in A : Holds(w, c)}) >= Need}
      [] Use = "final" -> older \cap Counted
\* What they tell about each ledger: its line in the newest register that has it.
Newer(c, d) == c.name > d.name \/ (c.name = d.name /\ Len(c.log) >= Len(d.log))
Told(A) == LET all == Usable(A)
               lines == [c \in all |-> LastLines(c)]
               names == UNION {{x.name : x \in lines[c]} : c \in all}
           IN {LET with == {c \in all : \E x \in lines[c] : x.name = n}
                   best == CHOOSE c \in with : \A d \in with : Newer(c, d)
               IN CHOOSE x \in lines[best] : x.name = n : n \in names}

Init ==
    /\ db = [chain |-> [o \in Owners |-> <<>>], pend |-> [o \in Owners |-> None], live |-> {}]
    /\ reg = [name |-> 1, base |-> {}, hint |-> {}, log |-> <<>>]
    /\ copyL = db /\ copyR = reg /\ copies = 0
    /\ list = {} /\ gather = <<>> /\ frozen = {} /\ alarm = FALSE /\ signed = {}
    /\ closedL = FALSE /\ closedR = FALSE /\ silentL = FALSE /\ silentR = FALSE
    /\ held = [w \in Witnesses |-> {}] /\ fence = [w \in Witnesses |-> 1]
    /\ made = 0 /\ regs = 1 /\ nextId = 1 /\ rounds = 0 /\ back = 0 /\ silents = 0

-----------------------------------------------------------------------------
\* Opening and saving.

\* Save a new name in the database, then write it on the outside list. An owner that the database
\* doesn't know gets a new family, because nothing there says that it had one.
WriteName(o) ==
    /\ ~closedL /\ o \notin db.live /\ db.pend[o] = None /\ made < MaxNames
    /\ made' = made + 1
    /\ LET family == IF db.chain[o] = <<>> THEN made' ELSE Current(o).name.family
           name == [owner |-> o, family |-> family, id |-> made']
       IN /\ db' = [db EXCEPT !.pend[o] = name]
          /\ list' = IF WriteFirst THEN list \cup {name} ELSE list
    /\ UNCHANGED <<nextId, registerVars, witnessVars, restoreVars>>

\* The register gives the next number: to a name that is waiting, to a ledger in use that has none, or
\* to a ledger that the register before this one had.
Unnumbered == (IF closedL THEN {} ELSE LiveNames \cup Waiting) \cup {b.name : b \in BaseOf(reg)}
Number(n) ==
    /\ ~closedR /\ n \in Unnumbered \ NamesIn(reg)
    /\ gather = <<>> \/ n \in LiveNames \cup Waiting
    /\ reg' = [reg EXCEPT !.log = Append(@, [k |-> "ledger", name |-> n])]
    /\ UNCHANGED <<ledgerVars, gather, frozen, alarm, signed, rounds, regs, witnessVars, restoreVars>>

MayOpen(o) ==
    \/ ~closedR /\ db.pend[o] \in NamesIn(reg)
    \/ IF db.chain[o] = <<>> THEN ~RegisterFirst ELSE LateAllowed
Open(o) ==
    /\ ~closedL /\ db.pend[o] # None /\ nextId <= MaxEntries /\ MayOpen(o)
    /\ LET name == db.pend[o]
           opening == [k |-> "open", id |-> nextId,
               named |-> {n \in list : n.family = name.family} \ {name},
               reach |-> {[name |-> l.name, size |-> Len(l.entries),
                           hash |-> IF ReachHash THEN Ids(l) ELSE None] : l \in Ledgers(o)}]
       IN db' = [chain |-> [db.chain EXCEPT ![o] = Append(@, [name |-> name, entries |-> <<opening>>])],
                 pend |-> [db.pend EXCEPT ![o] = None], live |-> db.live \cup {o}]
    /\ nextId' = nextId + 1
    /\ UNCHANGED <<list, made, registerVars, witnessVars, restoreVars>>

Add(o, e) ==
    /\ nextId <= MaxEntries /\ nextId' = nextId + 1
    /\ db' = [db EXCEPT !.chain[o][Len(db.chain[o])].entries = Append(@, e)]

Takes(o) == ~closedL /\ o \in db.live /\ (SaveAlone \/ ~closedR)
Save(o) ==
    /\ Takes(o) /\ Add(o, [k |-> "change", id |-> nextId])
    /\ UNCHANGED <<list, made, registerVars, witnessVars, restoreVars>>

\* An entry records the last line of each earlier ledger of the family, once enough witnesses answered.
\* With WaitClosed it also waits for a round that counts, lists the new ledger, and lists every earlier
\* one that it has as closed. The server learns from the witnesses' signatures that a round counts. It
\* may then record the newest lines that the answering witnesses hold, or only what that round says.
Settles(c, now) ==
    LET lines == LastLines(c) IN
    /\ ListsNew => \E x \in lines : x.name = now.name
    /\ \A x \in lines : x.name \in Earlier(now) => x.st = "closed"
Confirm(o, lines) ==
    /\ ~closedL /\ o \in db.live /\ ~IsConfirmed(Current(o))
    /\ LET now == Current(o) IN
       Add(o, [k |-> "confirm", id |-> nextId,
               last |-> IF CopyLast THEN {[name |-> x.name, ids |-> x.ids] :
                                            x \in {y \in lines : y.name.family = now.name.family /\ y.name # now.name}}
                        ELSE {}])
    /\ UNCHANGED <<list, made, registerVars, witnessVars, restoreVars>>
ConfirmAny(o) ==
    /\ o \in db.live
    /\ \/ \E A \in Quorums : Confirm(o, Told(A))
       \/ WaitClosed /\ \E c \in Counted : Settles(c, Current(o)) /\ Confirm(o, LastLines(c))
    /\ WaitClosed => \E c \in Counted : Settles(c, Current(o))

-----------------------------------------------------------------------------
\* Rounds.

\* What the register writes down for ledger n when it reads it now, or None if it can't go on.
Grew(ids, last) == IF LineHash THEN Prefix(last, ids) ELSE Len(last) <= Len(ids)
ReadLine(n) ==
    LET last == LastIds(reg, n)
        here == {l \in Everything : l.name = n}
        l == CHOOSE x \in here : TRUE
        fits == ~CompareLine \/ Grew(Ids(l), last)
    IN IF here = {} THEN
            IF \E o \in db.live : n \in Earlier(Current(o)) THEN [ids |-> last, st |-> "closed"]
            ELSE [ids |-> last, st |-> "silent"]
       ELSE IF n \notin LiveNames THEN
            \* Closed by a restart. If it reaches less far than its last line, the line stays.
            [ids |-> IF fits THEN Ids(l) ELSE last, st |-> "closed"]
       ELSE IF ~IsConfirmed(l) THEN [ids |-> last, st |-> "waiting"]
       ELSE IF fits THEN [ids |-> Ids(l), st |-> "open"]
       ELSE IF FreezeOne THEN [ids |-> last, st |-> IF MarkFrozen THEN "frozen" ELSE "open"]
       ELSE None
Failed(n) == \E l \in Everything : l.name = n /\ n \in LiveNames /\ IsConfirmed(l)
                 /\ CompareLine /\ ~Grew(Ids(l), LastIds(reg, n))

MayRound == ~closedR /\ ~alarm /\ (RecoverFirst => reg.base # None)
NextName == Numbered(reg.log)[Len(gather) + 1]
\* Ledgers are read one after another, in the order of their numbers.
Read ==
    /\ MayRound /\ rounds < MaxRounds /\ Len(gather) < Cardinality(NamesIn(reg))
    /\ \/ \* It can't be reached: its old line stays.
          /\ gather' = Append(gather, [ids |-> LastIds(reg, NextName), st |-> "silent"])
          /\ UNCHANGED frozen
       \/ /\ ~closedL /\ ReadLine(NextName) # None
          /\ gather' = Append(gather, ReadLine(NextName))
          /\ frozen' = IF Failed(NextName) THEN frozen \cup {NextName} ELSE frozen
       \/ /\ ~ListAll /\ ~closedL /\ ReadLine(NextName) # None
          /\ ReadLine(NextName).ids = LastIds(reg, NextName)
          /\ gather' = Append(gather, [ids |-> <<>>, st |-> "left out"])
          /\ UNCHANGED frozen
    /\ UNCHANGED <<ledgerVars, reg, alarm, signed, rounds, regs, witnessVars, restoreVars>>

\* If no ledger could be reached, nobody could say which ones have no number.
AllNumbered ==
    /\ {b.name : b \in BaseOf(reg)} \subseteq NamesIn(reg)
    /\ (closedL \/ \A i \in 1..Len(gather) : gather[i].st = "silent") \/ LiveNames \subseteq NamesIn(reg)
EndRound ==
    /\ MayRound /\ gather # <<>> /\ Len(gather) = Cardinality(NamesIn(reg))
    /\ RegisterAll => AllNumbered
    /\ reg' = [reg EXCEPT !.log = Append(@, [k |-> "round", lines |-> gather])]
    /\ gather' = <<>> /\ rounds' = rounds + 1
    /\ UNCHANGED <<ledgerVars, frozen, alarm, signed, regs, witnessVars, restoreVars>>

Sign(A) ==
    /\ MayRound /\ reg.log # <<>> /\ Last(reg.log).k = "round" /\ Checkpoint \notin signed
    /\ IF CheckOutside /\ \E w \in A : \E h \in held[w] : h.name = reg.name /\ ~Extends(Checkpoint, h)
         THEN alarm' = TRUE /\ UNCHANGED signed
         ELSE signed' = signed \cup {Checkpoint} /\ UNCHANGED alarm
    /\ UNCHANGED <<ledgerVars, reg, gather, frozen, rounds, regs, witnessVars, restoreVars>>

Keep(w, c) ==
    /\ c.name >= fence[w] /\ ~Holds(w, c)
    /\ \A h \in held[w] : h.name = c.name => Extends(c, h)
    /\ held' = [held EXCEPT ![w] = {h \in @ : h.name # c.name} \cup {c}]
    /\ UNCHANGED <<ledgerVars, registerVars, fence, restoreVars>>

\* A new register gets the last lines from the witnesses. Its own copy fills in the others.
Recover(A) ==
    /\ ~closedR /\ reg.base = None
    /\ LET told == Told(A) IN
       reg' = [reg EXCEPT !.base = told \cup {h \in reg.hint : \A x \in told : x.name # h.name}]
    /\ fence' = IF FenceOld THEN [w \in Witnesses |-> IF w \in A THEN reg.name ELSE fence[w]] ELSE fence
    /\ UNCHANGED <<ledgerVars, gather, frozen, alarm, signed, rounds, regs, held, restoreVars>>

-----------------------------------------------------------------------------
\* Trouble.

\* The register's server stops. What it had read for the round is gone.
Stop == gather # <<>> /\ gather' = <<>>
    /\ UNCHANGED <<ledgerVars, reg, frozen, alarm, signed, rounds, regs, witnessVars, restoreVars>>

Parts == IF Shared THEN {{"ledgers", "register"}} ELSE {{"ledgers"}, {"register"}}
Copy(part) ==
    /\ copies < MaxCopies /\ back < MaxBack /\ copies' = copies + 1
    /\ "ledgers" \in part => ~closedL
    /\ "register" \in part => ~closedR
    /\ copyL' = IF "ledgers" \in part THEN db ELSE copyL
    /\ copyR' = IF "register" \in part THEN reg ELSE copyR
    /\ <<copyL', copyR'>> # <<copyL, copyR>>
    /\ UNCHANGED <<ledgerVars, registerVars, witnessVars, closedL, closedR, silentL, silentR, back, silents>>

\* An earlier copy takes the place of a database. If nobody knows, it just goes on.
Restore(part, unknown) ==
    /\ back < MaxBack /\ back' = back + 1
    /\ unknown => silents < MaxSilent /\ ("ledgers" \in part => ~closedL) /\ ("register" \in part => ~closedR)
    /\ silents' = silents + (IF unknown THEN 1 ELSE 0)
    /\ IF "ledgers" \in part
         THEN db' = copyL /\ closedL' = ~unknown /\ silentL' = unknown
         ELSE UNCHANGED <<db, closedL, silentL>>
    /\ IF "register" \in part
         THEN reg' = copyR /\ closedR' = ~unknown /\ silentR' = unknown /\ gather' = <<>> /\ alarm' = FALSE
         ELSE UNCHANGED <<reg, closedR, silentR, gather, alarm>>
    /\ UNCHANGED <<list, made, nextId, frozen, signed, rounds, regs, witnessVars, copyL, copyR, copies>>

\* The history number changes, after a restore or when a person answers an alert. What the database
\* held is closed. In one database, the register and the ledgers share the number.
NewNumber(part) ==
    /\ \/ "ledgers" \in part /\ (closedL \/ frozen \cap LiveNames # {})
       \/ "register" \in part /\ (closedR \/ alarm)
    /\ IF "ledgers" \in part
         THEN /\ db' = [db EXCEPT !.live = {}, !.pend = [o \in Owners |-> None]]
              /\ closedL' = FALSE /\ silentL' = FALSE /\ frozen' = {}
         ELSE UNCHANGED <<db, closedL, silentL, frozen>>
    /\ IF "register" \in part
         THEN /\ regs' = regs + 1
              /\ LET lines == LastLines(reg) IN
                 reg' = [name |-> regs', base |-> None, log |-> <<>>,
                         hint |-> lines \cup {[name |-> n, ids |-> <<>>, st |-> "silent"] :
                                                n \in NamesIn(reg) \ {x.name : x \in lines}}
                                        \cup (IF reg.base = None THEN {h \in reg.hint : \A x \in lines : x.name # h.name} ELSE {})]
              /\ closedR' = FALSE /\ silentR' = FALSE /\ gather' = <<>> /\ alarm' = FALSE
         ELSE UNCHANGED <<reg, regs, closedR, silentR, gather, alarm>>
    /\ UNCHANGED <<list, made, nextId, signed, rounds, witnessVars, copyL, copyR, copies, back, silents>>

Next ==
    \/ \E o \in Owners : WriteName(o) \/ Open(o) \/ Save(o) \/ ConfirmAny(o)
    \/ \E n \in Unnumbered : Number(n)
    \/ Read \/ EndRound \/ Stop
    \/ \E A \in Quorums : Sign(A) \/ Recover(A)
    \/ \E w \in Witnesses : \E c \in signed : Keep(w, c)
    \/ \E part \in Parts : Copy(part) \/ NewNumber(part) \/ \E unknown \in BOOLEAN : Restore(part, unknown)
Spec == Init /\ [][Next]_vars

-----------------------------------------------------------------------------
\* Promises.

\* Every ledger that took a change is on the outside list or in the register.
NoneMissing == \A l \in Everything : Len(l.entries) > 1 => l.name \in list \cup NamesIn(reg)

\* In one register, a number always means the same ledger, and every round lists every number.
NumbersStay ==
    /\ \A c, d \in Counted : (c.name = d.name \/ ~FullName) =>
          LET a == Numbered(c.log) b == Numbered(d.log) IN Prefix(a, b) \/ Prefix(b, a)
    /\ \A c \in Counted : \A i \in RoundsIn(c.log) :
          LET lines == c.log[i].lines IN
          /\ Len(lines) = Len(Numbered(SubSeq(c.log, 1, i)))
          /\ \A j \in 1..Len(lines) : lines[j].st # "left out"

\* In rounds that count, a ledger's line never shrinks, never changes what it said and never goes away.
LinesOnlyGrow ==
    /\ \A c \in Counted : \A i, j \in RoundsIn(c.log) : i < j =>
          \A n \in 1..Len(c.log[i].lines) : Prefix(c.log[i].lines[n].ids, c.log[j].lines[n].ids)
    /\ \A c, d \in Counted : c.name < d.name =>
          \A x \in LastLines(c) : \E y \in LastLines(d) : y.name = x.name /\ Prefix(x.ids, y.ids)

\* If a ledger went on after a restore, its openings and the rounds together show what is gone: the
\* database reached less far than a line that counts, held something else, or didn't have that ledger.
LossShows == (~closedL /\ ~silentL) => \A c \in Counted : \A x \in LastLines(c) : \A o \in db.live :
    Current(o).name.family = x.name.family =>
        \/ \E l \in Ledgers(o) : l.name = x.name /\ Prefix(x.ids, Ids(l))
        \/ \E l \in Ledgers(o) : \E r \in Opening(l).reach : r.name = x.name
              /\ (r.size < Len(x.ids) \/ (r.hash # None /\ ~Prefix(x.ids, r.hash)))
        \/ /\ \A l \in Ledgers(o) : l.name # x.name
           /\ \E l \in Ledgers(o) : x.name \in Opening(l).named

\* What a ledger recorded as the last line of an earlier one stays the last. So the ledger alone shows
\* everything that a round covered and a restore lost.
RecordedIsLast == ~silentL => \A o \in db.live : \A e \in ConfirmOf(Current(o)) :
    \A c \in Counted : \A x \in LastLines(c) : x.name \in Earlier(Current(o)) =>
        \E y \in e.last : y.name = x.name /\ Prefix(x.ids, y.ids)

\* With any one witness gone, another can still give the contents of every checkpoint that counts.
LastLineKnown == \A c \in Counted : \A gone \in Witnesses : \E w \in Keepers \ {gone} : Holds(w, c)

\* A line that says "open" is from a ledger that passed the comparison.
OpenIsChecked == \A i \in 1..Len(gather) : gather[i].st = "open" => Numbered(reg.log)[i] \notin frozen

\* One ledger that fails doesn't hold up the round.
OneBadOnly == (MayRound /\ ~closedL /\ Len(gather) < Cardinality(NamesIn(reg))) => ReadLine(NextName) # None

\* An open ledger takes changes, whatever happens to the register and the witnesses.
SavingNeverWaits == \A o \in db.live : ~closedL => Takes(o)

\* After a restore, an owner who had a ledger doesn't wait for the register.
OwnersGoOn == \A o \in Owners : (~closedL /\ db.chain[o] # <<>> /\ db.pend[o] # None) => MayOpen(o)

\* A new owner's ledger has its number when it opens.
NewHasNumber == [][\A o \in db'.live \ db.live :
    db.chain[o] = <<>> => ~closedR /\ db.pend[o] \in NamesIn(reg)]_vars

\* If a round could read any ledger, it lists every ledger in use.
RoundsListAll == [][\A n \in LiveNames : (rounds' > rounds /\ ~closedL
    /\ \E i \in 1..Len(gather) : gather[i].st # "silent") => n \in NamesIn(reg)]_vars

\* The server never signs against a checkpoint that counts already.
SignsWhatFits == [][\A c \in signed' \ signed : \A d \in Counted : c.name = d.name => Extends(c, d)]_vars

-----------------------------------------------------------------------------
\* Each must be violated, or the model never reaches the case.

\* A restore between getting a number and opening. The number belongs to a ledger that never was.
CaseNeverOpened == ~\E n \in NamesIn(reg) : n \notin Waiting /\ ~closedL /\ \A l \in Everything : l.name # n
    /\ nextId > 1 /\ n.id = made /\ ~(\E c \in signed : \E x \in LastLines(c) : x.name = n)
CaseRestoredInRound == ~(gather # <<>> /\ closedL)
\* The register forgot a ledger that is still in use.
CaseForgotten == ~(~closedR /\ back > 0 /\ \E n \in LiveNames : n \notin NamesIn(reg))
CaseGrewBack == ~\E n \in frozen : \E l \in Everything : l.name = n /\ Len(l.entries) = Len(LastIds(reg, n))
CaseAlarm == ~alarm
\* A new register listed the ledgers, and its round counts.
CaseNewRegisterCounts == ~\E c, d \in Counted : c.name < d.name
CaseWentOnAlone == ~\E o \in db.live : closedR /\ Len(db.chain[o]) > 1
CaseRecorded == ~\E o \in db.live : \E e \in ConfirmOf(Current(o)) : e.last # {}
\* After a restore, the new ledger recorded the last lines and is in a round that counts.
CaseBackInRounds == ~\E o \in db.live : ConfirmOf(Current(o)) # {} /\ \E c \in Counted :
    \E x \in LastLines(c) : x.name = Current(o).name /\ x.st = "open"
\* Limits. An old copy that nobody knows of took changes, and no round has compared it yet.
CaseUnknownCopy == ~(silentL /\ frozen = {} /\ \E o \in db.live : \E c \in Counted : \E x \in LastLines(c) :
    x.name = Current(o).name /\ Len(x.ids) <= Len(Current(o).entries) /\ ~Prefix(x.ids, Ids(Current(o))))
\* One witness holds a round of an older register that shows more than the new ledger recorded. The round
\* doesn't count. RecordedIsLast says that it never will.
CaseLeftOver == ~\E o \in db.live : \E e \in ConfirmOf(Current(o)) : \E w \in Witnesses : \E c \in held[w] :
    \E x \in LastLines(c) : \E y \in e.last : y.name = x.name /\ Len(y.ids) < Len(x.ids) /\ Prefix(y.ids, x.ids)
\* The restored database doesn't know an owner who had a ledger. That owner's next ledger has a new
\* family, so nothing in it mentions the lost one. Only the register's line does.
CaseOwnerForgotten == ~\E o \in db.live : ~silentL /\ \E c \in Counted : \E x \in LastLines(c) :
    x.name.owner = o /\ x.ids # <<>> /\ x.name.family # Current(o).name.family
Perms == Permutations(Witnesses) \cup Permutations(Owners)
=============================================================================
