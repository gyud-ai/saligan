------------------------------- MODULE Policy -------------------------------
(*
When is a ledger late in adopting new signing rules?

The register holds a round now and then, and asks each witness to sign it. A round is final once Need
witnesses have signed it. A ledger may adopt new rules once its server knows that a round that covers
them is final. Afterwards the checking tool sees only which rounds are final. It doesn't see when they
became final, or when the server learned it. So it counts: the Count-th final round that covers the
rules, in the order of the rounds, is the deadline. What a ledger saves after it was read for that
round, under the older rules, is late.

The question is for which Count that is fair: when the deadline round was held, the server must already
have known that it could adopt.

The new rules are in the register before the first round here, so every round covers them.

How a witness answers is from the public witness protocol, c2sp.org/tlog-witness: a request names the
last checkpoint that the server thinks the witness signed, and the witness refuses it if that is wrong.

Simplified:
 - Requests and answers can be lost, late or repeated. The server can go on without an answer.
 - Requests aren't listed one by one. `from` says which rounds a witness may still have a fitting request
   for: each round that was the newest at some time since the server learned the witness's last one. After
   the witness signs one of them, the others name the wrong last checkpoint.
 - The server never guesses what a witness signed. A request names only what it learned from the witness,
   and so `from` stays 0 after a signature until the answer arrives. With guesses that are right, the
   fourth round would be too early.
 - Everything about ledgers is left out, except that a ledger reads the server's knowledge at once.
 - If the register is restored, Need witnesses answer and tell what they signed. They sign nothing more
   for the register before. The new one takes back the newest round that any of them holds, and forgets
   which ones it knew to be final.

Not covered: a server that lies about what it knows, a ledger that can't reach the register, a
restore that loses the new rules altogether, several new versions at once, and whether anything ever
finishes. Witnesses that lie are covered only by Liars: they sign anything, and the server never learns it.

Checked for: three witnesses and up to 6 rounds, or 5 rounds and one restore, or 4 rounds and two. Four
witnesses, also if one lies, and 5 rounds without a restore. Five witnesses, Count = 5 and 5 rounds
without a restore. README.md lists the setups.
*)
EXTENDS Naturals, FiniteSets, TLC

CONSTANTS
    Witnesses, Liars,
    Need,           \* witnesses that must sign before a round is final
    MaxRounds, MaxRestarts,
    Count,          \* which final round is the deadline
    Sure,           \* signatures that a round needs to count: Need, and one more for each witness that may lie
    \* Rules:
    NewestOnly,     \* the server asks for a signature on its newest round only
    NamesLast,      \* a witness refuses a request that names another last checkpoint than its own
    FenceOld,       \* a witness that answered a new register signs nothing more for earlier ones
    CarryOn,        \* the count goes on across a restart; off: it starts again in each register
    WaitFirst,      \* after a restart, no second round is held before the server knows that the first is final
    SkipFirst       \* the first round after a restart is never the deadline

VARIABLES
    regOf,      \* for each round held so far, the register that held it
    knew,       \* the rounds that were held when the server already knew that one was final
    reg,        \* the register in use
    from,       \* for each witness and register, the first round that a fitting request can be for; 0: none
    signed,     \* for each witness, the rounds it signed
    fence,      \* for each witness, the oldest register it still signs for
    learned,    \* for each witness, the rounds that the server knows it signed
    lost        \* rounds that a restart didn't take back

vars == <<regOf, knew, reg, from, signed, fence, learned, lost>>

Honest == Witnesses \ Liars
Rounds == DOMAIN regOf
Max(S) == IF S = {} THEN 0 ELSE CHOOSE x \in S : \A y \in S : y <= x
\* The last round of register r in S.
LastOf(S, r) == Max({i \in S : regOf[i] = r})

Final == {i \in Rounds : Cardinality({w \in Honest : i \in signed[w]} \cup Liars) >= Need}
\* The first round that register r held.
FirstOf(r) == CHOOSE i \in Rounds : regOf[i] = r /\ \A j \in Rounds : regOf[j] = r => i <= j
FirstAfterRestart(i) == regOf[i] > 1 /\ i = FirstOf(regOf[i])
KnownFinal(i) == Cardinality({w \in Honest : i \in learned[w]}) >= Need
Knows == \E i \in Rounds : KnownFinal(i)

Init ==
    /\ regOf = <<>> /\ knew = {} /\ reg = 1 /\ lost = {}
    /\ from = [w \in Honest |-> [r \in 1..MaxRestarts + 1 |-> IF r = 1 THEN 1 ELSE 0]]
    /\ signed = [w \in Honest |-> {}] /\ learned = [w \in Honest |-> {}] /\ fence = [w \in Honest |-> 1]

\* A round is held by the clock, whether or not any witness can be reached.
Hold ==
    /\ Cardinality(Rounds) < MaxRounds
    /\ (WaitFirst /\ reg > 1 /\ \E i \in Rounds : regOf[i] = reg) => KnownFinal(FirstOf(reg))
    /\ LET i == Cardinality(Rounds) + 1 IN
       /\ regOf' = [j \in 1..i |-> IF j = i THEN reg ELSE regOf[j]]
       /\ knew' = IF Knows THEN knew \cup {i} ELSE knew
    /\ UNCHANGED <<reg, from, signed, fence, learned, lost>>

Sign(w, i) ==
    LET r == regOf[i] IN
    /\ r >= fence[w] /\ i > LastOf(signed[w], r)
    /\ NamesLast => from[w][r] # 0
    /\ NewestOnly => i >= from[w][r]
    /\ signed' = [signed EXCEPT ![w] = @ \cup {i}]
    /\ from' = IF NamesLast THEN [from EXCEPT ![w][r] = 0] ELSE from
    /\ UNCHANGED <<regOf, knew, reg, fence, learned, lost>>

\* An answer arrives, or the server asks the witness what it holds.
Learn(w) ==
    /\ learned[w] # signed[w]
    /\ learned' = [learned EXCEPT ![w] = signed[w]]
    /\ from' = [from EXCEPT ![w][reg] = IF @ = 0 THEN Cardinality(Rounds) ELSE @]
    /\ UNCHANGED <<regOf, knew, reg, signed, fence, lost>>

\* The register was restored and starts again.
Restart(A) ==
    /\ reg <= MaxRestarts /\ reg' = reg + 1
    /\ LET taken == Max(UNION {signed[w] : w \in A}) IN
       /\ taken > 0
       /\ lost' = lost \cup {i \in Rounds : regOf[i] = regOf[taken] /\ i > taken}
                       \cup {i \in Rounds : regOf[i] > regOf[taken]}
    /\ learned' = [w \in Honest |-> IF w \in A THEN signed[w] ELSE {}]
    /\ fence' = IF FenceOld THEN [w \in Honest |-> IF w \in A THEN reg + 1 ELSE fence[w]] ELSE fence
    /\ from' = [w \in Honest |-> [from[w] EXCEPT ![reg + 1] = Cardinality(Rounds) + 1]]
    /\ UNCHANGED <<regOf, knew, signed>>

Next ==
    \/ Hold
    \/ \E w \in Honest : Learn(w) \/ \E i \in Rounds : Sign(w, i)
    \/ \E A \in SUBSET Honest : Cardinality(A) = Need /\ Restart(A)
Spec == Init /\ [][Next]_vars

-----------------------------------------------------------------------------
\* Promises.

\* The final rounds that count, up to round i, and the rounds that can be the deadline.
Sured == {i \in Rounds : Cardinality({w \in Honest : i \in signed[w]} \cup Liars) >= Sure}
Counted(i) == {j \in Sured : j <= i /\ (CarryOn \/ regOf[j] = regOf[i])}
Deadlines == {i \in Sured : Cardinality(Counted(i)) >= Count /\ ~(SkipFirst /\ FirstAfterRestart(i))}

\* Nothing is called late that was saved before its server could know that it may adopt the rules.
NeverUnfair == Deadlines \subseteq knew

\* A restart doesn't start the count again. Once enough rounds are final, every further one is a deadline,
\* unless it is the first after a restart.
CountGoesOn == \A i \in Sured :
    (Cardinality({j \in Sured : j <= i}) >= Count /\ ~FirstAfterRestart(i)) => i \in Deadlines

\* A round that a restart left out never becomes final, so it can't change the count afterwards.
LostStaysLost == Final \cap lost = {}

-----------------------------------------------------------------------------
\* Each must be violated, or the model never reaches the case.

CaseDeadline == Deadlines = {}
\* A deadline was reached in a register that was restored, with final rounds from before it.
CaseAfterRestart == ~\E i \in Deadlines : regOf[i] > 1 /\ \E j \in Sured : regOf[j] < regOf[i]
\* An older round became final after a newer one was held.
CaseLateFinal == [][~\E i \in Final' \ Final : \E j \in Final : j > i]_vars
\* No deadline is reached, although as many rounds as it takes are final: each was the first one after
\* a restart, or came before the count was full. A server that is restored after every round can do this.
CaseNeverDue == ~(Deadlines = {} /\ Cardinality(Sured) >= Count)
Perms == Permutations(Honest)
=============================================================================
