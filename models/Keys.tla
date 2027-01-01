-------------------------------- MODULE Keys --------------------------------
(*
A change of the server's keys, while some witnesses are away.

The server has a pair of keys, one of each kind. An entry names the next pair. Every checkpoint that
covers it is signed with both pairs, until the old pair is destroyed. A witness trusts one pair at a
time. It signs a checkpoint if one signature from its pair is valid. It moves to the next pair only with
the entry and all four signatures on a checkpoint that covers it.

A liar may have some of the server's keys from the start, but never a whole pair (`Stolen`). With
LateTheft, a liar also finds a whole old pair, once the server believes that it's destroyed.

Simplified:
 - A checkpoint is its size. Hashes, proofs and signatures are taken to work.
 - Requests arrive late or never. A witness gets all of a checkpoint's signatures or only one of them,
   with the entry or without.
 - What a witness says about its keys reaches the server at once. A witness that lies says what suits it.
 - When a pair is destroyed, the server loses all old signatures that no rule tells it to keep.

Not covered: a pair stolen before the change, which needs another way to hand out keys, a restore
during a change, a witness that only follows the standard and is changed by hand, and whether anything
ever finishes.

Checked for: three witnesses, one change and up to 4 entries, or two changes and 4 entries. Four witnesses,
of which one lies, for one change and 3 entries. README.md lists the setups.
*)
EXTENDS Naturals, FiniteSets, TLC

CONSTANTS
    Witnesses, Liars,
    Need,           \* witnesses that must sign before a checkpoint is final
    MaxSize, MaxChanges,
    Stolen,         \* keys that a liar has: NoKey, OneKey or MixedKeys
    LateTheft,
    \* Rules:
    SignBoth,       \* while the old pair exists, both pairs sign; off: only the new one
    MoveNeedsAll,   \* a witness moves only with all four signatures; off: one is enough
    FinalFirst,     \* the old pair is destroyed only after a final checkpoint with four signatures
    MostMoved,      \* and only after Need witnesses said that they moved
    OnePair,        \* the tool needs both signatures of one pair; off: one of each kind is enough
    KeepFinal,      \* the server keeps the first final checkpoint with four signatures of every change
    KeepLast,       \* and the last checkpoint that has all four, final or not
    OneAtATime      \* no new change before the old pair is destroyed

VARIABLES
    size,       \* entries in the register
    at,         \* for each change so far, the number of its entry. Change p goes from pair p to p + 1
    oldest,     \* the oldest pair that still exists
    made,       \* for each size, all signatures ever made on that checkpoint
    stored,     \* for each size, those that the server still has
    kept,       \* the sizes of the checkpoints that it keeps with all their signatures
    key,        \* for each honest witness, the pair it trusts
    got,        \* and the signatures it has on the last checkpoint it signed
    signed,     \* and the sizes it signed
    fooled      \* and whether a liar got it to sign a false checkpoint, or to move to a liar's keys

vars == <<size, at, oldest, made, stored, kept, key, got, signed, fooled>>

\* For Stolen: none, one of the first pair, or one of each kind from two different pairs.
NoKey == {}
OneKey == {<<1, "ed">>}
MixedKeys == {<<1, "ed">>, <<2, "ml">>}

Kinds == {"ed", "ml"}
Pair(p) == {p} \X Kinds
Honest == Witnesses \ Liars
Newest == Cardinality(DOMAIN at) + 1
Sizes == 1..MaxSize
Max(S) == IF S = {} THEN 0 ELSE CHOOSE x \in S : \A y \in S : y <= x
Min(S) == CHOOSE x \in S : \A y \in S : x <= y
LastOf(w) == Max(signed[w])
Signers(s) == {w \in Honest : s \in signed[w]} \cup Liars
\* Checkpoints that show change p with all four signatures.
Shows(p) == {s \in Sizes : Pair(p) \cup Pair(p + 1) \subseteq made[s]}

Init ==
    /\ size = 1 /\ at = <<>> /\ oldest = 1 /\ kept = {}
    /\ made = [s \in Sizes |-> {}] /\ stored = made
    /\ key = [w \in Honest |-> 1] /\ got = [w \in Honest |-> {}]
    /\ signed = [w \in Honest |-> {}] /\ fooled = [w \in Honest |-> "no"]

witnessVars == <<key, got, signed, fooled>>
Grow ==
    /\ size < MaxSize /\ size' = size + 1
    /\ UNCHANGED <<at, oldest, made, stored, kept, witnessVars>>
Change ==
    /\ size < MaxSize /\ size' = size + 1
    /\ Newest <= MaxChanges /\ (OneAtATime => oldest = Newest)
    /\ at' = [p \in 1..Newest |-> IF p = Newest THEN size + 1 ELSE at[p]]
    /\ UNCHANGED <<oldest, made, stored, kept, witnessVars>>

SignNow ==
    /\ LET lines == IF SignBoth THEN UNION {Pair(p) : p \in oldest..Newest} ELSE Pair(Newest) IN
       /\ made' = [made EXCEPT ![size] = @ \cup lines]
       /\ stored' = [stored EXCEPT ![size] = @ \cup lines]
    /\ made' # made
    /\ UNCHANGED <<size, at, oldest, kept, witnessVars>>

\* A request arrives. With the entry, it may move the witness to the next pair.
Receive(w, s, lines, entry) ==
    LET p == key[w]
        have == lines \cup (IF s = LastOf(w) THEN got[w] ELSE {})
        moves == /\ entry /\ p < Newest /\ at[p] <= s
                 /\ MoveNeedsAll => Pair(p) \cup Pair(p + 1) \subseteq have
    IN /\ fooled[w] = "no" /\ s >= LastOf(w) /\ s > 0
       /\ lines \cap Pair(p) # {}
       /\ signed' = [signed EXCEPT ![w] = @ \cup {s}]
       /\ got' = [got EXCEPT ![w] = have]
       /\ key' = [key EXCEPT ![w] = IF moves THEN p + 1 ELSE p]
       /\ UNCHANGED <<size, at, oldest, made, stored, kept, fooled>>

Destroy ==
    LET p == oldest
        final == {s \in Shows(p) : Cardinality(Signers(s)) >= Need}
        keep == (IF KeepFinal /\ final # {} THEN {Min(final)} ELSE {})
                  \cup (IF KeepLast THEN {Max(Shows(p))} ELSE {})
    IN /\ p < Newest /\ Shows(p) # {}
       /\ FinalFirst => final # {}
       /\ MostMoved => Cardinality({w \in Honest : key[w] > p} \cup Liars) >= Need
       /\ oldest' = p + 1
       /\ kept' = kept \cup keep
       /\ stored' = [s \in Sizes |-> IF s \in kept' THEN stored[s] ELSE stored[s] \ Pair(p)]
       /\ UNCHANGED <<size, at, made, witnessVars>>

\* A liar sends a false checkpoint that extends the witness's last one, and names keys of its own.
LiarHas == Stolen \cup (IF LateTheft THEN UNION {Pair(p) : p \in 1..oldest - 1} ELSE {})
Fool(w) ==
    /\ fooled[w] # "moved" /\ LiarHas \cap Pair(key[w]) # {}
    /\ fooled' = [fooled EXCEPT ![w] =
           IF ~MoveNeedsAll \/ Pair(key[w]) \subseteq LiarHas THEN "moved" ELSE "signed"]
    /\ fooled' # fooled
    /\ UNCHANGED <<size, at, oldest, made, stored, kept, key, got, signed>>

Next ==
    \/ Grow \/ Change \/ SignNow \/ Destroy
    \/ \E w \in Honest : \/ Fool(w)
                         \/ \E s \in Sizes : \E entry \in BOOLEAN :
                            \E lines \in {made[s]} \cup {{l} : l \in made[s]} : Receive(w, s, lines, entry)
Spec == Init /\ [][Next]_vars

-----------------------------------------------------------------------------
\* Promises.

\* A witness can always follow: the server can still sign with its pair, or has a checkpoint with all
\* four signatures that isn't older than the witness's last one. Nobody has to change its keys by hand.
CanCatchUp == \A w \in Honest : LET p == key[w] IN
    (fooled[w] = "no" /\ p < oldest) =>
        \E s \in Sizes : /\ s >= LastOf(w) /\ s >= at[p]
                         /\ Pair(p) \cup Pair(p + 1) \subseteq stored[s] \cup (IF s = LastOf(w) THEN got[w] ELSE {})

\* The checking tool can follow too: for each pair that is gone, there is a final checkpoint that covers
\* the change with all four signatures.
ToolCanFollow == \A p \in 1..oldest - 1 : \E s \in Sizes :
    s >= at[p] /\ Pair(p) \cup Pair(p + 1) \subseteq stored[s] /\ Cardinality(Signers(s)) >= Need

\* While its pair exists, a witness can check every new checkpoint.
CanSign == \A w \in Honest : key[w] >= oldest => made[size] = {} \/ made[size] \cap Pair(key[w]) # {}

\* Once the old pair is gone, enough witnesses can sign without catching up first.
EnoughGoOn == Cardinality({w \in Honest : key[w] >= oldest} \cup Liars) >= Need

\* A liar without a whole pair can't get an honest witness to trust the liar's keys.
NoForeignKeys == ~LateTheft => \A w \in Honest : fooled[w] # "moved"

\* A false checkpoint never becomes final, also if the old pair turns up after the change.
NoFalseFinal ==
    LET passes == IF OnePair THEN \E p \in 1..Newest : Pair(p) \subseteq LiarHas
                  ELSE \A k \in Kinds : \E p \in 1..Newest : <<p, k>> \in LiarHas
    IN ~(passes /\ Cardinality({w \in Honest : fooled[w] # "no"} \cup Liars) >= Need)

-----------------------------------------------------------------------------
\* Each must be violated, or the model never reaches the case.

CaseAway == ~\E w \in Honest : signed[w] = {} /\ oldest > 1
\* A witness signed with the old pair after the change, and never got the entry.
CaseNoEntry == ~\E w \in Honest : key[w] < oldest /\ LastOf(w) >= at[key[w]]
CaseTwoBehind == ~\E w \in Honest : key[w] + 2 <= oldest
CaseFooled == ~\E w \in Honest : fooled[w] = "signed"
CaseLateTheft == ~(LateTheft /\ \E w \in Honest : fooled[w] = "moved")
Perms == Permutations(Honest)
=============================================================================
