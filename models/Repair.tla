------------------------------- MODULE Repair -------------------------------
(*
One ledger fails, and only that one starts again. The register and the other ledgers go on. Later the
failed ledger may be repaired in a separate copy. Everyone is honest here.

Part of the database is put back to an older state, or loses entries, and nobody says so. That can
touch several ledgers at once, and can happen again at any time. A round finds a ledger that no longer
fits its last line, and marks it as failed. That ledger closes and another one takes its place.

Entries are kept apart from the saved hashes, because a damaged database can still have the hash of an
entry that is gone. A quick round trusts the saved hashes. A full round reads every entry.

Simplified:
 - The register and its ledgers share one database, so a round reads all of them at one moment.
 - The register is never damaged, and every round becomes final. Waiting longer for a final round is a
   run in which the next step comes later.
 - A hash of a ledger is the entries it covers, in order. Entry 0 stands for one that is missing.
   The server only learns whether the entries fit a round's hash, not where they begin to differ.
 - One change can have several events, which are saved together and share an idempotency key.
 - Closing a ledger and opening the next is one step. The opening and the confirmation aren't entries.
 - A copy for a repair is some state of that ledger, from before or after the damage, with all its contents.
 - The host application keeps its own list of deletions, which loses nothing.
 - Its other data is in the same database, so the damage can put it back to an older state too, or not.
   It keeps the idempotency key of a change together with what the change did. TrackHost turns this on.

Not covered: damage to the register, to a closed ledger or to a repaired copy; a restart of everything,
before or after a repair; servers or witnesses that lie; copied servers; the outside list of names; who
opens the next ledger, so also the rule that the server sometimes waits for a person; the contents that
stay in the damaged original or return to a ledger in use; idempotency keys that are deleted; a repair
put together from several copies; and whether anything ever finishes.

The sizes that were checked are in README.md. They are small.
*)
EXTENDS Naturals, Sequences, FiniteSets

CONSTANTS
    None, Owners, MaxEntries, MaxLedgers, MaxRounds, MaxDamage, MaxDeletes,
    MaxEvents,      \* the most events that one change has
    TrackHost,      \* follow the host application's own data too
    Holes,          \* entries can also go missing while the saved hashes stay
    \* Rules in the plan:
    OneOnly,        \* only the failed ledger closes; off: all of them do
    CompareLine,    \* a ledger is compared with its last line before the line is replaced
    MarkFirst,      \* a round marks a ledger as failed before the ledger closes
    Recheck,        \* after a failure, every other ledger is checked again from its entries
    MatchRounds,    \* a repair must match every round that covered the ledger; off: only the size
    OneCopy,        \* after a repair, the damaged original isn't counted
    FollowDeleted,  \* a repair leaves out the contents that a deletion on record names
    \* Rules that this model adds to the plan:
    CheckNewest,    \* the check after a failure uses the newest line; off: the one before the failure
    CheckSaved,     \* that check also compares the entries with the saved hashes
    CheckWhole,     \* that check and a full round also look for changes that lack some of their events
    ReachEntries,   \* an opening says what the entries still give; off: what the saved hashes say
    OpenEnd,        \* the uncertain stretch has no last number; off: it ends where the failure round does
    From,           \* where it begins: at the last "full" round, at the "round" before the failure, or at
                    \* the full round only if the failed ledger "shows" missing entries
    NameBranch,     \* in the failed ledger, it begins at the newest round that the entries still fit
    StartEarly,     \* but never after the start that the other ledgers use
    ProvenOnly,     \* in a failed ledger, only entries up to that round count as saved
    WholeOnly,      \* a change counts only if all its events are there
    CutAtLine,      \* a repair ends at the last line; off: it keeps what the copy has beyond it
    NameRepeats,    \* a repair names the changes that were saved again in the meantime
    NameOnce,       \* a repair names none for an entry that another repair already named as a repeat
    DeletedList,    \* a repair also follows the host application's own list of deletions
    DeleteByKey,    \* a deletion reaches every entry with the same idempotency key
    DeleteReaches,  \* a deletion after the repair reaches the repaired copy
    SayUnproven,    \* a change that is there but doesn't count gets its own answer, and not "new"
    HostChecks      \* the host application looks in its own data before it does the work; off: it goes by the answer

VARIABLES
    ent,     \* every entry ever saved: [key, place, of: events in its change, del: the entry it deletes or 0, led, num]
    led,     \* ledgers by number: [own, ids, saved, st, bad: failed the check, reach, last]
    lines,   \* the rounds; each has a line for every ledger: [ids, st]
    full,    \* the last full round, or 0
    failAt,  \* the last round that marked a ledger as failed
    todo,    \* ledgers that are still to be checked again
    named,   \* uncertain stretches: [led, after, upto]
    rep,     \* repaired copies: [ids, has: entries whose contents it has, also: entries named as repeats]
    gone,    \* the host application's list: entries whose contents were deleted
    past,    \* ghost: for each ledger, what it was before each damage
    lost,    \* ghost: entries that damage took away: [id, by]
    hit,     \* ghost: for each damage, the last round before it, and the ledgers where it can be found
    work,    \* the changes whose work is in the host application's own data
    slip     \* ghost: what went wrong when a change was sent again
host == <<work, slip>>
vars == <<ent, led, lines, full, failAt, todo, named, rep, gone, past, lost, hit, work, slip>>

Range(s) == {s[i] : i \in 1..Len(s)}
Prefix(a, b) == Len(a) <= Len(b) /\ SubSeq(b, 1, Len(a)) = a
Max(S) == CHOOSE x \in S : \A y \in S : y <= x
Common(a, b) == Max({n \in 0..Len(a) : n <= Len(b) /\ SubSeq(a, 1, n) = SubSeq(b, 1, n)})
\* What is there before the first entry that is missing.
UntilGap(s) == SubSeq(s, 1, Max({n \in 0..Len(s) : \A m \in 1..n : s[m] # 0}))
NoEnd == 99

N == Len(led)
Rounds == Len(lines)
LineAt(r, i) == IF r = 0 \/ i > Len(lines[r]) THEN <<>> ELSE lines[r][i].ids
LastLine(i) == LineAt(Rounds, i)
Live == {i \in 1..N : led[i].st = "live"}
InUse(o) == {i \in Live : led[i].own = o}
Earlier(i) == {j \in 1..(i - 1) : led[j].own = led[i].own}
Ids(s) == Range(s) \ {0}

\* The events of one change are saved together, so they follow each other.
Mates(x) == {y \in 1..Len(ent) : ent[x].place + y = x + ent[y].place /\ ent[y].key = ent[x].key /\ ent[y].led = ent[x].led}
Complete(X) == {x \in X : Mates(x) \subseteq X}
AllWhole(s) == Complete(Ids(s)) = Ids(s)
Whole(X) == IF WholeOnly THEN Complete(X) ELSE X

\* What the checking tool counts, as <<copy, entry>>. An entry that a round doesn't cover has no proof.
\* The server can't see where a ledger leaves its last line, only which rounds its entries still fit.
Matches(i) == Max({0} \cup {Len(LineAt(r, i)) : r \in {q \in 1..Rounds : Prefix(LineAt(q, i), led[i].ids)}})
Original(i) == Whole(Ids(IF led[i].st = "live" \/ ~ProvenOnly THEN led[i].ids ELSE SubSeq(led[i].ids, 1, Matches(i))))
Repaired(i) == IF rep[i] = None THEN {} ELSE Whole(Ids(rep[i].ids))
Repeats == UNION {rep[i].also : i \in {j \in 1..N : rep[j] # None}}
CountedIn(i) ==
    (IF rep[i] = None \/ ~OneCopy THEN {<<"original", x>> : x \in Original(i)} ELSE {})
    \cup {<<"repaired", x>> : x \in Repaired(i)}
Counted(o) == {c \in UNION {CountedIn(i) : i \in {j \in 1..N : led[j].own = o}} :
                  ent[c[2]].key # 0 /\ c[2] \notin Repeats}
Event(x) == <<ent[x].key, ent[x].place>>
CountedEvents(o) == {Event(c[2]) : c \in Counted(o)}
\* The keys that the server finds when a change is sent again.
Finds(o) == {ent[x].key : x \in UNION {Original(i) \cup Repaired(i) : i \in {j \in 1..N : led[j].own = o}}}
\* The keys that are anywhere in its ledgers, also where they don't count.
Knows(o) == {ent[x].key : x \in UNION {Ids(led[i].ids) : i \in {j \in 1..N : led[j].own = o}}} \cup Finds(o)
Answer(o, k) == IF k \in Finds(o) THEN "saved" ELSE IF SayUnproven /\ k \in Knows(o) THEN "unproven" ELSE "new"

Init ==
    /\ ent = <<>> /\ lines = <<>> /\ full = 0 /\ failAt = 0 /\ todo = {} /\ named = {}
    /\ led = [i \in 1..Owners |->
                [own |-> i, ids |-> <<>>, saved |-> <<>>, st |-> "live", bad |-> FALSE, reach |-> <<>>, last |-> None]]
    /\ rep = [i \in 1..Owners |-> None]
    /\ past = [i \in 1..Owners |-> {}]
    /\ gone = {} /\ lost = {} /\ hit = <<>> /\ work = {} /\ slip = {}

-----------------------------------------------------------------------------
Add(i, key, del, events) ==
    LET first == Len(ent)
        new == [n \in 1..events |-> first + n]
    IN
    /\ first + events <= MaxEntries
    /\ ent' = ent \o [n \in 1..events |-> [key |-> key, place |-> n, of |-> events, del |-> del, led |-> i,
                                         num |-> Len(led[i].ids) + n]]
    /\ led' = [led EXCEPT ![i].ids = @ \o new, ![i].saved = @ \o new]

Save(o) == \E i \in InUse(o) : \E events \in 1..MaxEvents :
    /\ Add(i, Len(ent) + 1, 0, events)
    /\ work' = IF TrackHost THEN work \cup {Len(ent) + 1} ELSE work
    /\ UNCHANGED <<lines, full, failAt, todo, named, rep, gone, past, lost, hit, slip>>

\* A change that is sent again. It is saved unless the server finds it where it counts. The host application
\* does the work if its own data doesn't have it, or, without HostChecks, if the server calls the change new.
Resend(o) == \E i \in InUse(o) : \E k \in {ent[x].key : x \in {y \in 1..Len(ent) : led[ent[y].led].own = o}} \ {0} :
    LET answer == Answer(o, k)
        does == IF HostChecks THEN k \notin work ELSE answer = "new"
    IN
    /\ IF answer = "saved" THEN UNCHANGED <<ent, led>> ELSE Add(i, k, 0, ent[k].of)
    /\ IF ~TrackHost THEN UNCHANGED host ELSE
         /\ work' = IF does THEN work \cup {k} ELSE work
         /\ slip' = slip \cup (IF does /\ k \in work THEN {"twice"} ELSE {})
                         \cup (IF k \notin work' THEN {"missing"} ELSE {})
                         \cup (IF answer = "new" /\ k \in Knows(o) THEN {"known"} ELSE {})
    /\ UNCHANGED <<lines, full, failAt, todo, named, rep, gone, past, lost, hit>>

\* The entries that a deletion of entry t reaches.
Same(t) == IF DeleteByKey THEN {x \in 1..Len(ent) : Event(x) = Event(t)} ELSE {t}
Delete(o) == \E i \in InUse(o) : \E t \in 1..Len(ent) :
    /\ led[ent[t].led].own = o /\ ent[t].key # 0 /\ t \notin gone /\ Cardinality(gone) < MaxDeletes
    /\ Add(i, 0, t, 1)
    /\ gone' = gone \cup {t}
    /\ rep' = [j \in 1..N |-> IF rep[j] = None \/ ~DeleteReaches THEN rep[j]
                              ELSE [rep[j] EXCEPT !.has = @ \ Same(t)]]
    /\ UNCHANGED <<lines, full, failAt, todo, named, past, lost, hit, work, slip>>

-----------------------------------------------------------------------------
\* Part of the database goes back to an older state, or loses entries. Each ledger that is touched keeps
\* its first k entries. Its saved hashes go back with them, or stay.
Damage ==
    /\ Len(hit) < MaxDamage
    /\ \E S \in SUBSET {i \in Live : led[i].ids # <<>>} \ {{}} :
       \E keep \in [S -> 0..(MaxEntries - 1)] : \E hole \in [S -> IF Holes THEN BOOLEAN ELSE {FALSE}] :
         /\ \A i \in S : keep[i] < Len(led[i].ids)
         /\ led' = [i \in 1..N |-> IF i \notin S THEN led[i] ELSE
                IF hole[i] THEN [led[i] EXCEPT !.ids = [n \in 1..Len(@) |-> IF n <= keep[i] THEN @[n] ELSE 0]]
                ELSE [led[i] EXCEPT !.ids = SubSeq(@, 1, keep[i]), !.saved = SubSeq(@, 1, keep[i])]]
         /\ past' = [i \in 1..N |-> IF i \in S THEN past[i] \cup {led[i].ids} ELSE past[i]]
         /\ lost' = lost \cup {[id |-> x, by |-> Len(hit) + 1] :
                                 x \in UNION {Ids(led[i].ids) \ Ids(led'[i].ids) : i \in S}}
         /\ hit' = Append(hit, [round |-> Rounds, leds |-> {i \in S : hole[i] \/ keep[i] < Len(LastLine(i)) \/ ~AllWhole(led'[i].ids)}])
         /\ \E w \in {work} \cup {{k \in work : k < h} : h \in work} : work' = w
    /\ UNCHANGED <<ent, lines, full, failAt, todo, named, rep, gone, slip>>

-----------------------------------------------------------------------------
\* A round. It writes a line for every ledger, and marks those that no longer fit their last line.
Waits(i) == Earlier(i) # {} /\ led[i].last = None
Fits(i, all) ==
    /\ CompareLine => Prefix(LastLine(i), IF all THEN led[i].ids ELSE led[i].saved)
    /\ all => led[i].ids = led[i].saved /\ (CheckWhole => AllWhole(led[i].ids))
Round(all) ==
    LET now == Rounds + 1
        fails == {i \in Live : led[i].bad \/ ~Fits(i, all)}
        line(i) == IF i \in fails \/ led[i].st = "failed" THEN [ids |-> LastLine(i), st |-> "failed"]
                   ELSE IF led[i].st = "closed" THEN [ids |-> LastLine(i), st |-> "closed"]
                   ELSE IF Waits(i) THEN [ids |-> <<>>, st |-> "waiting"]
                   ELSE [ids |-> IF all THEN led[i].ids ELSE led[i].saved, st |-> "open"]
        start == IF From = "full" \/ (From = "shows" /\ \E i \in fails : led[i].ids # led[i].saved) THEN full ELSE Rounds
        from(i) == Len(LineAt(start, i))
        branch(i) == IF NameBranch THEN Matches(i) ELSE Len(LastLine(i))
        after(i) == IF i \notin fails THEN from(i)
                    ELSE IF StartEarly /\ from(i) < branch(i) THEN from(i) ELSE branch(i)
    IN
    /\ now <= MaxRounds
    /\ lines' = Append(lines, [i \in 1..N |-> line(i)])
    /\ led' = [i \in 1..N |-> IF i \in fails THEN [led[i] EXCEPT !.st = "failed"] ELSE led[i]]
    /\ full' = IF all THEN now ELSE full
    /\ IF fails = {} THEN /\ todo' = IF all THEN {} ELSE todo
                          /\ UNCHANGED <<named, failAt>>
       ELSE /\ failAt' = now
            /\ todo' = IF all \/ ~Recheck THEN {} ELSE Live \ fails
            /\ named' = named \cup {[led |-> i, after |-> after(i),
                                     upto |-> IF OpenEnd THEN NoEnd ELSE Len(led[i].ids)] : i \in Live}
    /\ UNCHANGED <<ent, rep, gone, past, lost, hit, work, slip>>

\* After a failure, the others are checked one after another while they go on. A ledger that doesn't pass
\* is marked by the next round.
Passes(i) ==
    /\ Prefix(IF CheckNewest THEN LastLine(i) ELSE LineAt(failAt - 1, i), led[i].ids)
    /\ CheckSaved => led[i].ids = led[i].saved
    /\ CheckWhole => AllWhole(led[i].ids)
CheckAgain(i) ==
    /\ i \in todo /\ todo' = todo \ {i}
    /\ led' = [led EXCEPT ![i].bad = ~Passes(i)]
    /\ UNCHANGED <<ent, lines, full, failAt, named, rep, gone, past, lost, hit, work, slip>>

\* The failed ledger closes, and the next one of that owner opens.
Replace(i) ==
    /\ N < MaxLedgers
    /\ led[i].st = "failed" \/ (~MarkFirst /\ i \in Live /\ led[i].bad)
    /\ LET family == Earlier(i) \cup {i} IN
       led' = Append([j \in 1..N |-> IF j = i \/ (~OneOnly /\ j \in Live) THEN [led[j] EXCEPT !.st = "closed"] ELSE led[j]],
                [own |-> led[i].own, ids |-> <<>>, saved |-> <<>>, st |-> "live", bad |-> FALSE, last |-> None,
                 reach |-> [j \in 1..N |-> IF j \notin family THEN <<>>
                                           ELSE IF ReachEntries THEN UntilGap(led[j].ids) ELSE led[j].saved]])
    /\ rep' = Append(rep, None) /\ past' = Append(past, {}) /\ todo' = todo \ {i}
    /\ UNCHANGED <<ent, lines, full, failAt, named, gone, lost, hit, work, slip>>

\* The new ledger records the last line of each earlier one, once a round lists it and shows them closed.
Confirm(i) ==
    /\ i \in Live /\ Waits(i) /\ Rounds > 0 /\ Len(lines[Rounds]) >= i
    /\ \A j \in Earlier(i) : lines[Rounds][j].st = "closed"
    /\ led' = [led EXCEPT ![i].last = [j \in Earlier(i) |-> LastLine(j)]]
    /\ UNCHANGED <<ent, lines, full, failAt, todo, named, rep, gone, past, lost, hit, work, slip>>

-----------------------------------------------------------------------------
\* A repair, from an older copy c of the closed ledger i.
OnRecord(i, ids) == {ent[x].del : x \in Ids(ids) \cup UNION {Ids(led[j].ids) : j \in {k \in 1..N : led[k].own = led[i].own}}} \ {0}
Repair(i) ==
    /\ led[i].st = "closed" /\ rep[i] = None /\ LastLine(i) # <<>>
    /\ \E whole \in past[i] \cup {led[i].ids} : \E n \in 1..Len(whole) :
       LET c == SubSeq(whole, 1, n)
           ids == IF CutAtLine THEN SubSeq(c, 1, Len(LastLine(i))) ELSE c
           deleted == (IF FollowDeleted THEN OnRecord(i, ids) ELSE {}) \cup (IF DeletedList THEN gone ELSE {})
           same == {Event(x) : x \in {y \in Whole(Ids(ids)) \ (IF NameOnce THEN Repeats ELSE {}) : ent[y].key # 0}}
       IN /\ n >= Len(LastLine(i))
          /\ MatchRounds => \A r \in 1..Rounds : Prefix(LineAt(r, i), c)
          /\ rep' = [rep EXCEPT ![i] = [ids |-> ids, has |-> Ids(ids) \ UNION {Same(t) : t \in deleted},
                 also |-> IF ~NameRepeats THEN {} ELSE
                          {x \in UNION {{y[2] : y \in CountedIn(j)} : j \in (1..N) \ {i}} : Event(x) \in same}]]
    /\ UNCHANGED <<ent, led, lines, full, failAt, todo, named, gone, past, lost, hit, work, slip>>

Next ==
    \/ \E o \in 1..Owners : Save(o) \/ Resend(o) \/ Delete(o)
    \/ Damage
    \/ \E all \in BOOLEAN : Round(all)
    \/ \E i \in 1..N : CheckAgain(i) \/ Replace(i) \/ Confirm(i) \/ Repair(i)
Spec == Init /\ [][Next]_vars

-----------------------------------------------------------------------------
\* Promises.

\* A ledger's line never shrinks and never changes what it said.
LinesOnlyGrow == \A r \in 2..Rounds : \A i \in 1..Len(lines[r - 1]) : Prefix(lines[r - 1][i].ids, lines[r][i].ids)

\* Every ledger that closed has a round that says it failed.
FailureOnRecord == \A i \in 1..N : led[i].st = "closed" =>
    \E r \in 1..Rounds : i <= Len(lines[r]) /\ lines[r][i].st = "failed"

\* If a closed ledger lacks something that a round covers, the next ledger's opening shows it.
LossShows == \A i \in 1..N : \A j \in Earlier(i) :
    Prefix(LastLine(j), led[i].reach[j]) => Prefix(LastLine(j), led[j].ids)

\* What a ledger recorded as the last line of an earlier one stays the last.
RecordedIsLast == \A i \in 1..N : led[i].last # None => \A j \in Earlier(i) : LastLine(j) = led[i].last[j]

\* Once a ledger that some damage touched is marked as failed, every entry that the same damage took from
\* any ledger is covered by a round or lies in an uncertain stretch.
Uncertain(x) == \E u \in named : u.led = ent[x].led /\ ent[x].num > u.after /\ ent[x].num <= u.upto
Covered(x) == x \in Range(LastLine(ent[x].led))
LossIsNamed == \A l \in lost :
    (\E i \in hit[l.by].leds : led[i].st # "live") => Covered(l.id) \/ Uncertain(l.id)

\* Once the check after a failure is done, no ledger in use is behind the line of that round or has
\* entries missing, unless the next round will mark it or it was damaged later.
FoundTogether == (failAt > 0 /\ todo = {}) => \A i \in Live :
    \/ led[i].bad
    \/ Prefix(LineAt(failAt, i), led[i].ids) /\ 0 \notin Range(led[i].ids) /\ AllWhole(led[i].ids)
    \/ \E d \in Range(hit) : d.round >= failAt /\ i \in d.leds

\* Every entry that only the damaged original has lies in an uncertain stretch too.
LeftIsNamed == \A i \in 1..N : led[i].st # "live" => \A x \in Ids(led[i].ids) : Covered(x) \/ Uncertain(x)

\* A repaired copy is exactly what the rounds covered.
RepairIsProven == \A i \in 1..N : rep[i] # None => rep[i].ids = LastLine(i)

\* No event of a change is counted twice.
CountedOnce == \A o \in 1..Owners : Cardinality(Counted(o)) = Cardinality(CountedEvents(o))

\* When the server says that a change was saved already, all its events count.
AnswerIsTrue == \A o \in 1..Owners : \A k \in Finds(o) \ {0} : \A n \in 1..ent[k].of : <<k, n>> \in CountedEvents(o)

\* When a change is sent again, its work isn't done a second time, and afterwards it is there.
WorkOnce == "twice" \notin slip
WorkIsThere == "missing" \notin slip
\* The server never calls a change new while one of its ledgers still has an entry of it.
NewIsUnknown == "known" \notin slip

\* A repaired copy never has the contents of a change that was deleted.
DeletedStaysGone == \A i \in 1..N : rep[i] # None =>
    {Event(x) : x \in rep[i].has} \cap {Event(x) : x \in gone} = {}

\* A ledger stops only because a round marked it as failed.
OthersGoOn == [][\A i \in 1..N : led[i].st = "live" /\ led'[i].st # "live" => led'[i].st = "failed"]_vars

\* A ledger that passes the check after a failure holds what its newest line and its saved hashes say.
CheckFinds == [][\A i \in todo \ todo' : (i \in Live /\ led'[i].st = "live" /\ ~led'[i].bad /\ Rounds' = Rounds) =>
    Prefix(LastLine(i), led[i].ids) /\ led[i].ids = led[i].saved]_vars

-----------------------------------------------------------------------------
\* Each must be violated, or the model never reaches the case.
CaseTwoTogether == ~(Rounds > 0 /\ Cardinality({i \in 1..Len(lines[Rounds]) : lines[Rounds][i].st = "failed"}) > 1)
\* The check after a failure finds another ledger.
CaseFailsInCheck == ~\E i \in Live : led[i].bad
CaseDamageInCheck == ~(Len(hit) > 1 /\ todo # {})
CaseReplacementFails == ~\E i \in 1..N : Earlier(i) # {} /\ led[i].st = "failed"
CaseBothRepaired == ~\E i \in 1..N : rep[i] # None /\ \E j \in Earlier(i) : rep[j] # None
CaseSentAgain == ~\E i \in 1..N : rep[i] # None /\ rep[i].also # {}
CaseDeletedInRepair == ~\E i \in 1..N : rep[i] # None /\ {x \in Ids(rep[i].ids) : ent[x].key # 0} # rep[i].has \cap {x \in 1..Len(ent) : ent[x].key # 0}
CaseHalfChange == ~\E i \in Live : led[i].ids = led[i].saved /\ ~AllWhole(led[i].ids)
\* The newest round that fits says less than the entries do.
CaseFitsEarlierRound == ~\E i \in 1..N : led[i].st = "failed" /\ Matches(i) < Common(led[i].ids, LastLine(i))
CaseUnproven == ~\E o \in 1..Owners : \E k \in {ent[x].key : x \in 1..Len(ent)} \ {0} : Answer(o, k) = "unproven" /\ InUse(o) # {}
\* Limits. Another ledger lost entries and uses their numbers again. Nothing shows which ones, only the stretch.
CaseNumberUsedAgain == ~\E l \in lost : LET i == ent[l.id].led IN
    /\ i \in Live /\ failAt > 0 /\ Uncertain(l.id) /\ Len(led[i].ids) >= ent[l.id].num /\ led[i].ids[ent[l.id].num] \notin {0, l.id}
\* Damage that left no ledger behind its last line is never found.
CaseNeverFound == ~\E l \in lost : hit[l.by].leds = {} /\ ~Covered(l.id) /\ ~Uncertain(l.id) /\ full = Rounds /\ Rounds > 0
=============================================================================
