-------------------------------- MODULE Lies --------------------------------
(*
What is left when the server or a witness lies, or one of the server's two keys is stolen?

A history is what the register said in each round, for one ledger: the entries that the ledger had. The
real server adds rounds honestly. Whoever holds the keys in `Stolen` can sign any other history. If both
keys are in it, that also stands for a server that lies itself. A witness that lies signs anything, and
tells or hides what it likes, but it can't make the server's signatures.

An honest witness signs a checkpoint if one of the server's signatures is valid and the checkpoint
extends the last one it signed. It doesn't look at the ledger inside. It keeps all that it signed.

The checking tool gets an export, which a liar may have made up, and copies from some of the witnesses.
It looks at every history and every ledger that the sizes here allow.

Simplified:
 - One ledger. An entry is a number. Hashes, proofs and signatures are taken to work.
 - The server's signatures reach the tool, whoever brings them.
 - After a restore, asking the witnesses and closing the old register is one step, and it happens once.

Not covered: contents that never reach the witnesses, several ledgers, openings and confirmations, what
follows after a person was asked, a change of keys (see Keys), and whether anything ever finishes.

Checked for: three witnesses that are honest, and four or six of which one lies. At most two rounds, one
ledger with up to two entries, and one restore. README.md lists the setups.
*)
EXTENDS Naturals, Sequences, FiniteSets, TLC

CONSTANTS
    Witnesses, Liars,
    Need,           \* witnesses that must sign before a checkpoint is final, and that must answer
    Stolen,         \* the kinds of the server's keys that a liar has: NoKey, OneKey or BothKeys
    MaxRounds,
    \* Rules:
    OnlyGrows,      \* an honest witness signs only what extends the last one it signed
    BothKinds,      \* a checkpoint is final only with both of the server's signatures
    AskWitnesses,   \* the tool needs copies from Need witnesses; off: the export is enough
    EveryRound,     \* the tool compares the ledger with every round; off: with the last one only
    BothToRestore,  \* a restore stops if the newest round has only one valid signature
    FenceOld        \* a witness that answered a new register signs nothing more for the old one

VARIABLES
    real,       \* the real server's history
    signed,     \* the real histories that the real server signed
    kept,       \* for each honest witness, the histories it signed
    closed,     \* the witnesses that closed the old register
    taken       \* what the restore took back, or <<>> before there is one

vars == <<real, signed, kept, closed, taken>>

NoKey == {}
OneKey == {"ed"}
BothKeys == {"ed", "ml"}

Kinds == {"ed", "ml"}
Honest == Witnesses \ Liars
Entries == {<<1>>, <<1, 2>>, <<2>>}
Histories == UNION {[1..n -> Entries] : n \in 1..MaxRounds}
Prefix(a, b) == Len(a) <= Len(b) /\ SubSeq(b, 1, Len(a)) = a
Agree(a, b) == Prefix(a, b) \/ Prefix(b, a)
Last(s) == s[Len(s)]
Groups == {A \in SUBSET Witnesses : Cardinality(A) = Need}

\* The server's valid signatures that can be on a history.
Lines(h) == IF h \in signed THEN Kinds ELSE Stolen
Enough(h) == IF BothKinds THEN Lines(h) = Kinds ELSE Lines(h) # {}
Signers(h) == {w \in Honest : h \in kept[w]} \cup Liars
Final == {h \in Histories : Enough(h) /\ Cardinality(Signers(h)) >= Need}

Init == real = <<>> /\ signed = {} /\ kept = [w \in Honest |-> {}] /\ closed = {} /\ taken = <<>>

\* The real server holds a round. Its ledger only grew.
Hold(e) ==
    /\ taken = <<>> /\ Len(real) < MaxRounds
    /\ real # <<>> => Prefix(Last(real), e)
    /\ real' = Append(real, e)
    /\ UNCHANGED <<signed, kept, closed, taken>>
SignReal ==
    /\ taken = <<>> /\ real # <<>> /\ real \notin signed
    /\ signed' = signed \cup {real}
    /\ UNCHANGED <<real, kept, closed, taken>>

\* A request from the real server, or from a liar that has a key.
Keep(w, h) ==
    /\ w \notin closed /\ Lines(h) # {} /\ h \notin kept[w]
    /\ OnlyGrows => \A k \in kept[w] : Prefix(k, h)
    /\ kept' = [kept EXCEPT ![w] = @ \cup {h}]
    /\ UNCHANGED <<real, signed, closed, taken>>

\* The real server was restored. The witnesses in A answer, and a liar among them offers `lies`. The
\* server takes the newest that it is offered. If two contradict each other, or if that one has only one
\* valid signature, it takes nothing and asks a person.
Restore(A, lies) ==
    LET offered == UNION {kept[w] : w \in A \cap Honest} \cup lies IN
    /\ taken = <<>> /\ offered # {}
    /\ lies # {} => A \cap Liars # {} /\ \A h \in lies : Lines(h) # {}
    /\ \A a, b \in offered : Agree(a, b)
    /\ LET newest == CHOOSE h \in offered : \A k \in offered : Prefix(k, h) IN
       /\ BothToRestore => Lines(newest) = Kinds
       /\ taken' = newest
    /\ closed' = IF FenceOld THEN A ELSE {}
    /\ UNCHANGED <<real, signed, kept>>

Next ==
    \/ SignReal \/ \E e \in Entries : Hold(e)
    \/ \E h \in Histories : \E w \in Honest : Keep(w, h)
    \/ \E A \in Groups : \E lies \in {{}} \cup {{h} : h \in Histories} : Restore(A, lies)
Spec == Init /\ [][Next]_vars

-----------------------------------------------------------------------------
\* The checking tool. An export is the register's history and the ledger's entries.
Fits(h, hist, ledger) ==
    /\ Prefix(h, hist)
    /\ IF EveryRound
         THEN /\ \A i \in 1..Len(h) : Prefix(h[i], ledger)
              /\ \A i, j \in 1..Len(h) : i < j => Prefix(h[i], h[j])
         ELSE Prefix(Last(h), ledger)
\* It passes if all copies fit, and one that fits is final. A witness that lies can only help the export
\* by keeping quiet, or by giving what fits.
Passes(A, hist, ledger) ==
    /\ AskWitnesses => \A w \in A \cap Honest : \A h \in kept[w] : Fits(h, hist, ledger)
    /\ \E h \in Final : Fits(h, hist, ledger)

-----------------------------------------------------------------------------
\* Promises.

\* Two histories that contradict each other never both become final.
OneHistory == \A a, b \in Final : Agree(a, b)

\* With at most one key stolen, only what the real server signed becomes final.
NoFalseFinal == Stolen # Kinds => Final \subseteq signed

\* If the tool passes an export, the export has all that any final checkpoint covered: every round, and
\* every entry that the ledger had in it. So a removed or changed entry shows.
ChangesShow == \A A \in Groups : \A hist \in Histories : \A ledger \in Entries :
    Passes(A, hist, ledger) => \A f \in Final :
        Prefix(f, hist) /\ \A i \in 1..Len(f) : Prefix(f[i], ledger)

\* A witness that lies can't make an honest server look guilty while no key is stolen.
NoFalseAlarm == (Stolen = {} /\ real # <<>>) =>
    \A w \in Honest : \A h \in kept[w] : Fits(h, real, Last(real))

\* With at most one key stolen, a restore takes back only what the real server signed.
TakenIsReal == (Stolen # Kinds /\ taken # <<>>) => taken \in signed

\* A restore takes back every final round, and none that it left out becomes final later.
RestoreKeepsFinal == (Stolen # Kinds /\ taken # <<>>) => \A f \in Final : Prefix(f, taken)

-----------------------------------------------------------------------------
\* Each must be violated, or the model never reaches the case.

\* A round in which the ledger lost an entry is final. No witness refuses it, and only the tool finds it.
CaseShrankFinal == ~\E f \in Final : \E i, j \in 1..Len(f) : i < j /\ ~Prefix(f[i], f[j])
\* One stolen key made an honest witness sign a false history. It then refuses the real one.
CaseWitnessStuck == ~(Stolen # Kinds /\ \E w \in Honest : \E h \in kept[w] : \E r \in signed : ~Agree(h, r))
\* One witness holds something else than what is final.
CaseTwoStories == ~\E w \in Honest : \E h \in kept[w] : \E f \in Final : ~Agree(h, f)
CasePasses == ~\E A \in Groups : \E h \in Histories : \E e \in Entries : Passes(A, h, e)
CaseRestored == ~(taken # <<>> /\ Final # {} /\ closed \cap Liars # {})
Perms == Permutations(Honest)
=============================================================================
