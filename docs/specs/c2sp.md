# How Saligan's checkpoints follow C2SP

The [decision record](../adr/accepted/security/2027-01-01-conform-to-c2sp-for-checkpoints.md) asks for a list of every MUST and SHOULD that applies to us, and the test that covers it. This is the part for the code that exists: making, reading and checking a checkpoint. It is for version 1.1.0 of each specification. Witnesses have no code yet, so [tlog-witness](https://c2sp.org/tlog-witness@v1.1.0) isn't here.

The tests are in [`checkpoint/tests.rs`](../../crates/saligan/src/checkpoint/tests.rs), unless another file is named.

## [signed-note](https://c2sp.org/signed-note@v1.1.0)

| Rule | Test, or what is missing |
|---|---|
| Base64 MUST be in its one standard form, and any other MUST be rejected | `refuses_what_is_not_a_checkpoint` |
| A note MUST be UTF-8, and MUST NOT have control characters other than newlines | `refuses_what_is_not_a_checkpoint` |
| A key's name MUST NOT be empty, or have spaces or plus signs | `checks_names`, `refuses_what_is_not_a_checkpoint` |
| A reader MUST accept at least 16 signatures, and SHOULD have a limit | `ignores_unknown_signatures_up_to_the_limit`. Our limit is 32 |
| Signatures from unknown keys MUST be ignored, even if the name or the ID is known | `ignores_unknown_signatures_with_a_known_name_or_id`, `ignores_unknown_signatures_with_long_names` |
| A signature from a known key MUST be checked, and a wrong one SHOULD reject the whole note | `refuses_any_wrong_signature_from_a_trusted_key` |
| Without a valid signature from a known key, the note MUST be rejected | `refuses_a_checkpoint_without_both_signatures`. We ask for two |
| The text MUST be ignored until a signature has been checked | `UncheckedCheckpoint` doesn't show it. An example that must not compile, in [`checkpoint.rs`](../../crates/saligan/src/checkpoint.rs) |
| Key IDs follow the RECOMMENDED form | `accepts_the_signature_in_the_specification` in [`keys.rs`](../../crates/saligan/src/checkpoint/keys.rs), and the comparison with Torchwood |
| One public key SHOULD NOT be used for two types of signature | The two kinds of key differ in type, so it can't happen here |

## [tlog-checkpoint](https://c2sp.org/tlog-checkpoint@v1.1.0)

| Rule | Test, or what is missing |
|---|---|
| The text has the name, the size and the root hash | `writes_the_form_in_the_specification`, `reads_the_example_in_the_specification` |
| Extension lines are NOT RECOMMENDED | We never write them, and refuse a checkpoint that has them: `refuses_what_is_not_a_checkpoint` |
| Two signatures MUST NOT have the same name and key ID | `refuses_what_is_not_a_checkpoint` |
| A log MUST NOT sign two checkpoints that contradict each other | **Not covered.** `SecretKeys::sign` says that its caller has to make sure. That caller has no code yet |
| ML-DSA-44 cosignatures SHOULD be used | `writes_the_form_in_the_specification` |
| The name of the log's keys SHOULD be the log's own name | `writes_the_form_in_the_specification`, `refuses_keys_of_another_ledger` |

## [tlog-cosignature](https://c2sp.org/tlog-cosignature@v1.1.0)

| Rule | Test, or what is missing |
|---|---|
| A name has at most 255 bytes | `checks_names`. This is for a ledger's name. An unknown signature may have a longer one |
| An ML-DSA-44 key signs the `CosignedSubtree` structure | `the_ml_dsa_44_key_signs_the_structure_in_the_specification`, and the comparison with Torchwood |
| A later checkpoint MUST NOT be smaller than an earlier one | **Not covered,** for the same reason as above |
| A name SHOULD look like an address without `https://` | **Not checked.** The design's form for a ledger's name does, but has no code yet |
| A reader MAY reject times in the future | We don't. The time is given to the caller |

The specification has no example of an ML-DSA-44 signature. Instead, [CI](../../.github/workflows/rust.yml) lets [Torchwood](https://github.com/FiloSottile/torchwood) check a checkpoint that Saligan signed, and the other way round. Torchwood accepts a checkpoint with one valid signature, so it is tried with each key alone and with both.
