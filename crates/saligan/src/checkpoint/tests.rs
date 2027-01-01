use ed25519_dalek::Signer as _;
use ml_dsa::signature::Keypair as _;
use ml_dsa::{MlDsa44, SigningKey};
use proptest::prelude::*;

use super::*;
use crate::tree::{Fingerprint, Tree};

const NAME: &str = "example.org/parcels";

fn time() -> SigningTime {
    SigningTime::from_unix_seconds(1_800_000_000).expect("it isn't 0")
}

/// Made-up keys for a ledger. A different `seed` gives a different pair.
fn keys_for(name: &str, seed: u8) -> SecretKeys {
    let origin = name.parse().expect("the tests use valid names");
    SecretKeys::from_seeds(origin, &[seed; 32], &[seed + 100; 32]).expect("any seed will do")
}

fn keys(seed: u8) -> SecretKeys {
    keys_for(NAME, seed)
}

fn head() -> TreeHead {
    let mut tree = Tree::new();
    for n in 0..5 {
        assert!(tree.push(&Fingerprint::from_bytes([n; 32])).is_ok());
    }
    tree.head()
}

fn sign(keys: &SecretKeys) -> String {
    let signed = keys.sign(head(), time()).expect("the keys work");
    signed.as_str().to_owned()
}

/// The three lines and the empty one, and then each signature line.
fn split(text: &str) -> (&str, Vec<&str>) {
    let end = text.find("\n\n").expect("there is an empty line") + 2;
    (&text[..end], text[end..].split_inclusive('\n').collect())
}

/// One checkpoint with the signature lines of several.
fn join(texts: &[&str]) -> String {
    let (body, _) = split(texts[0]);
    let lines: String = texts.iter().flat_map(|text| split(text).1).collect();
    format!("{body}{lines}")
}

fn parse(text: &str) -> Result<UncheckedCheckpoint, ParseError> {
    UncheckedCheckpoint::parse(text.as_bytes())
}

fn check(text: &str, trusted: &[&SecretKeys]) -> Result<CheckedCheckpoint, CheckError> {
    let trusted: Vec<_> = trusted
        .iter()
        .map(|keys| keys.public_keys().clone())
        .collect();
    parse(text).expect("the form is valid").check(&trusted)
}

#[test]
fn writes_the_form_in_the_specification() {
    let keys = keys(1);
    let text = sign(&keys);
    let (body, lines) = split(&text);
    let root = Base64::encode_string(head().root().as_bytes());
    assert_eq!(body, format!("{NAME}\n5\n{root}\n\n"));

    let lengths: Vec<_> = lines
        .iter()
        .map(|line| {
            let (start, signature) = line.trim_end().rsplit_once(' ').expect("there are spaces");
            assert_eq!(start, format!("— {NAME}"));
            decode(signature).expect("it's base64").len()
        })
        .collect();
    assert_eq!(lengths, [68, 2432]);
}

#[test]
fn accepts_what_it_signed() {
    let keys = keys(1);
    let checked = check(&sign(&keys), &[&keys]).expect("both signatures are right");
    assert_eq!(checked.origin().as_str(), NAME);
    assert_eq!(checked.head(), head());
    assert_eq!(checked.signed_at(), time());
}

#[test]
fn reads_the_example_in_the_specification() {
    let body =
        "example.com/behind-the-sofa\n20852163\nCsUYapGGPo4dkMgIAUqom/Xajj7h2fB2MPA3j2jxq2I=\n";
    let line = "— example.com/behind-the-sofa Az3grlgtzPICa5OS8npVmf1Myq/5IZniMp+ZJurmRDeOoRDe4URYN7u5/Zhcyv2q1gGzGku9nTo+zyWE+xeMcTOAYQ8=\n";
    let parsed = parse(&format!("{body}\n{line}")).expect("the example is valid");
    assert_eq!(parsed.body.text(), body);
    assert_eq!(parsed.body.head.size().get(), 20_852_163);
    assert_eq!(parsed.signatures.len(), 1);
    assert_eq!(parsed.signatures[0].text(), line);
    // The specification doesn't give the key.
    assert_eq!(parsed.check(&[]), Err(CheckError::MissingSignature));
}

/// Every field of `CosignedSubtree`, written out by hand.
#[test]
fn the_ml_dsa_44_key_signs_the_structure_in_the_specification() {
    let root = RootHash::from_bytes([0xab; 32]);
    let size = TreeSize::new(0x0102).expect("it's small");
    let body = Body {
        origin: "a.example".parse().expect("the name is valid"),
        head: TreeHead::new(size, root).expect("it isn't empty"),
    };
    let time = SigningTime::from_unix_seconds(0x0304).expect("it isn't 0");
    let mut expected = b"subtree/v1\n\0\x09a.example".to_vec();
    expected.extend([0, 0, 0, 0, 0, 0, 3, 4]);
    expected.extend(b"\x09a.example");
    expected.extend([0; 8]);
    expected.extend([0, 0, 0, 0, 0, 0, 1, 2]);
    expected.extend([0xab; 32]);
    assert_eq!(keys::cosigned_message(&body, time), expected);
}

/// The libraries that sign here and there are different, so a mistake in one of them would show.
#[test]
fn other_libraries_make_and_accept_the_same_signatures() {
    let ours = keys(1);
    let text = sign(&ours);
    let body = Body {
        origin: NAME.parse().expect("the name is valid"),
        head: head(),
    };
    let message = keys::cosigned_message(&body, time());
    let public = ours.public_keys();

    let ed25519 = ed25519_dalek::SigningKey::from_bytes(&[1; 32]);
    let signature = ed25519.sign(body.text().as_bytes()).to_bytes();
    let ed25519_line = SignatureLine {
        name: (&body.origin).into(),
        key_id: public.ed25519_id(),
        signature: signature.to_vec(),
    };
    // Ed25519 has only one signature for each text and key.
    assert_eq!(split(&text).1[0], ed25519_line.text());

    let ml_dsa_44 = SigningKey::<MlDsa44>::from_seed(&[101; 32].into());
    let made_here = decode(
        split(&text).1[1]
            .trim_end()
            .rsplit(' ')
            .next()
            .expect("it has parts"),
    )
    .expect("it's base64");
    let made_here =
        ml_dsa::Signature::<MlDsa44>::try_from(&made_here[12..]).expect("it's the right size");
    assert!(
        ml_dsa_44
            .verifying_key()
            .verify_with_context(&message, b"", &made_here)
    );

    let made_there = ml_dsa_44
        .expanded_key()
        .sign_deterministic(&message, b"")
        .expect("the context is short");
    let mut signature = time().as_unix_seconds().to_be_bytes().to_vec();
    signature.extend_from_slice(&made_there.encode());
    let ml_dsa_44_line = SignatureLine {
        name: (&body.origin).into(),
        key_id: public.ml_dsa_44_id(),
        signature,
    };
    let text = format!(
        "{}\n{}{}",
        body.text(),
        ed25519_line.text(),
        ml_dsa_44_line.text()
    );
    assert!(check(&text, &[&ours]).is_ok());
}

#[test]
fn refuses_a_checkpoint_without_both_signatures() {
    let keys = keys(1);
    let text = sign(&keys);
    let (body, lines) = split(&text);
    for line in lines {
        let alone = format!("{body}{line}");
        assert_eq!(check(&alone, &[&keys]), Err(CheckError::MissingSignature));
    }
    assert_eq!(check(&text, &[]), Err(CheckError::MissingSignature));
}

#[test]
fn refuses_one_signature_from_each_of_two_pairs() {
    let (old, new) = (keys(1), keys(2));
    let (old_text, new_text) = (sign(&old), sign(&new));
    let (body, old_lines) = split(&old_text);
    let (_, new_lines) = split(&new_text);
    for (one, other) in [(old_lines[0], new_lines[1]), (new_lines[0], old_lines[1])] {
        let mixed = format!("{body}{one}{other}");
        assert_eq!(
            check(&mixed, &[&old, &new]),
            Err(CheckError::MissingSignature)
        );
    }
}

#[test]
fn accepts_one_whole_pair_while_keys_change() {
    let (old, new) = (keys(1), keys(2));
    let text = join(&[&sign(&old), &sign(&new)]);
    for trusted in [&[&old][..], &[&new], &[&old, &new], &[&new, &old]] {
        assert!(check(&text, trusted).is_ok());
    }
    assert_eq!(check(&text, &[&keys(3)]), Err(CheckError::MissingSignature));
}

/// Even if the other pair's signatures are all right.
#[test]
fn refuses_any_wrong_signature_from_a_trusted_key() {
    let (old, new) = (keys(1), keys(2));
    let text = join(&[&sign(&old), &sign(&new)]);
    let (body, lines) = split(&text);
    for wrong in 0..4 {
        let lines: String = lines
            .iter()
            .enumerate()
            .map(|(i, line)| {
                let mut line = SignatureLine::parse(line.trim_end()).expect("it's valid");
                if i == wrong {
                    *line.signature.last_mut().expect("it isn't empty") ^= 1;
                }
                line.text()
            })
            .collect();
        let text = format!("{body}{lines}");
        assert_eq!(check(&text, &[&old, &new]), Err(CheckError::WrongSignature));
        // Whoever doesn't know the pair with the wrong signature ignores it.
        let (knows_it, does_not) = if wrong < 2 {
            (&old, &new)
        } else {
            (&new, &old)
        };
        assert_eq!(check(&text, &[knows_it]), Err(CheckError::WrongSignature));
        assert!(check(&text, &[does_not]).is_ok());
    }
}

#[test]
fn refuses_signatures_of_the_wrong_length() {
    let keys = keys(1);
    let text = sign(&keys);
    let (body, lines) = split(&text);
    for changed in 0..2 {
        for shorter in [true, false] {
            let lines: String = lines
                .iter()
                .enumerate()
                .map(|(i, line)| {
                    let mut line = SignatureLine::parse(line.trim_end()).expect("it's valid");
                    if i == changed && shorter {
                        line.signature.truncate(1);
                    } else if i == changed {
                        line.signature.push(0);
                    }
                    line.text()
                })
                .collect();
            let text = format!("{body}{lines}");
            assert_eq!(check(&text, &[&keys]), Err(CheckError::WrongSignature));
        }
    }
}

/// C2SP uses 0 for a signature on a part of the tree, which says nothing about the newest checkpoint.
#[test]
fn refuses_a_signature_without_a_time() {
    let ours = keys(1);
    let body = Body {
        origin: NAME.parse().expect("the name is valid"),
        head: head(),
    };
    let key = SigningKey::<MlDsa44>::from_seed(&[101; 32].into());
    let text = sign(&ours);
    let (start, lines) = split(&text);
    for (seconds, passes) in [
        (0, false),
        (1, true),
        (i64::MAX as u64, true),
        (1 << 63, false),
    ] {
        // `SigningTime` doesn't allow all of these, so this one skips its check.
        let message = keys::cosigned_message(&body, SigningTime(seconds));
        let made = key
            .expanded_key()
            .sign_deterministic(&message, b"")
            .expect("it's short");
        let mut signature = seconds.to_be_bytes().to_vec();
        signature.extend_from_slice(&made.encode());
        let line = SignatureLine {
            name: (&body.origin).into(),
            key_id: ours.public_keys().ml_dsa_44_id(),
            signature,
        };
        let text = format!("{start}{}{}", lines[0], line.text());
        assert_eq!(check(&text, &[&ours]).is_ok(), passes, "at {seconds}");
        assert_eq!(SigningTime::from_unix_seconds(seconds).is_ok(), passes);
    }
}

/// Keys belong to one ledger. Someone else's name in front of them doesn't help.
#[test]
fn refuses_keys_of_another_ledger() {
    let (ours, theirs) = (keys(1), keys_for("example.org/letters", 1));
    assert_eq!(
        check(&sign(&ours), &[&theirs]),
        Err(CheckError::MissingSignature)
    );
    let renamed = sign(&ours).replacen(NAME, "example.org/letters", 1);
    for trusted in [&ours, &theirs] {
        assert_eq!(
            check(&renamed, &[trusted]),
            Err(CheckError::MissingSignature)
        );
    }
}

#[test]
fn ignores_unknown_signatures_up_to_the_limit() {
    let keys = keys(1);
    let text = sign(&keys);
    let with_others = |others: usize| {
        let lines: String = (0..others)
            .map(|n| {
                let name =
                    KeyName::parse(&format!("witness.example/{n}")).expect("the name is valid");
                SignatureLine {
                    name,
                    key_id: [0; 4],
                    signature: vec![7; 72],
                }
                .text()
            })
            .collect();
        format!("{text}{lines}")
    };
    for total in [3, 16, MAX_SIGNATURES] {
        assert!(
            check(&with_others(total - 2), &[&keys]).is_ok(),
            "{total} signatures"
        );
    }
    let result = parse(&with_others(MAX_SIGNATURES - 1)).err();
    assert_eq!(result, Some(ParseError::TooManySignatures));
}

/// A key is known by its name and ID together. Either one alone can belong to someone else.
#[test]
fn ignores_unknown_signatures_with_a_known_name_or_id() {
    let keys = keys(1);
    let text = sign(&keys);
    let public = keys.public_keys();
    let (ours, theirs) = (NAME, "witness.example/1");
    let unknown_id = [0; 4];
    for (name, key_id) in [
        (theirs, public.ed25519_id()),
        (theirs, public.ml_dsa_44_id()),
        (ours, unknown_id),
    ] {
        let line = SignatureLine {
            name: KeyName::parse(name).expect("the name is valid"),
            key_id,
            signature: vec![7; 72],
        };
        let text = format!("{text}{}", line.text());
        assert!(check(&text, &[&keys]).is_ok(), "{name} {key_id:?}");
    }
}

/// Only a ledger's own name has a limit.
#[test]
fn ignores_unknown_signatures_with_long_names() {
    let keys = keys(1);
    let text = sign(&keys);
    for length in [255, 256, 5000] {
        let line = format!(
            "— {} {}\n",
            "a".repeat(length),
            Base64::encode_string(&[7; 76])
        );
        assert!(
            check(&format!("{text}{line}"), &[&keys]).is_ok(),
            "{length} bytes"
        );
    }
}

#[test]
fn refuses_what_is_not_a_checkpoint() {
    let root = Base64::encode_string(&[7; 32]);
    let zero = Base64::encode_string(&[0; 32]);
    // The last character holds two bits that must be 0.
    let loose = root.replace("c=", "d=");
    assert_ne!(root, loose);
    let line = format!("— {NAME} {}\n", Base64::encode_string(&[1; 68]));
    let empty_line = format!("— {NAME} {}\n", Base64::encode_string(&[1; 4]));
    let good = format!("{NAME}\n5\n{root}\n\n{line}");
    assert!(parse(&good).is_ok());

    let cases = [
        (String::new(), ParseError::NoSignatures),
        (format!("{NAME}\n5\n{root}\n"), ParseError::NoSignatures),
        (format!("{NAME}\n5\n{root}\n\n"), ParseError::NoSignatures),
        (good.trim_end().to_owned(), ParseError::NoSignatures),
        (good.replace('\n', "\r\n"), ParseError::ControlCharacter),
        (format!("{NAME}\n5\n\n{line}"), ParseError::MissingLine),
        (
            format!("{NAME}\n5\n{root}\nmore\n\n{line}"),
            ParseError::ExtensionLine,
        ),
        (
            format!("{NAME}\n5\n{root}\n\n\n{line}"),
            ParseError::ExtensionLine,
        ),
        (
            format!("\n5\n{root}\n\n{line}"),
            ParseError::Origin(InvalidOrigin::Empty),
        ),
        (
            format!("a b\n5\n{root}\n\n{line}"),
            ParseError::Origin(InvalidOrigin::Forbidden(' ')),
        ),
        (format!("{NAME}\n05\n{root}\n\n{line}"), ParseError::Size),
        (format!("{NAME}\n+5\n{root}\n\n{line}"), ParseError::Size),
        (format!("{NAME}\n-5\n{root}\n\n{line}"), ParseError::Size),
        (
            format!("{NAME}\n9223372036854775808\n{root}\n\n{line}"),
            ParseError::Size,
        ),
        (
            format!("{NAME}\n5\n{loose}\n\n{line}"),
            ParseError::RootHash,
        ),
        (
            format!("{NAME}\n5\n{}\n\n{line}", root.trim_end_matches('=')),
            ParseError::RootHash,
        ),
        (format!("{NAME}\n5\nAAAA\n\n{line}"), ParseError::RootHash),
        (format!("{NAME}\n0\n{zero}\n\n{line}"), ParseError::RootHash),
        (format!("{good}{line}"), ParseError::RepeatedKey),
        (format!("{good}{empty_line}"), ParseError::SignatureLine),
        (good.replace('—', "-"), ParseError::SignatureLine),
        (
            good.replace(&format!("— {NAME}"), "— "),
            ParseError::SignatureLine,
        ),
        (
            good.replace(&format!("— {NAME}"), "— a+b"),
            ParseError::SignatureLine,
        ),
        (
            format!("{good}— {NAME} AAAAAAAB\n").replace("AAAB\n", "AAA*\n"),
            ParseError::SignatureLine,
        ),
    ];
    for (text, expected) in cases {
        assert_eq!(parse(&text).err(), Some(expected), "{text:?}");
    }
    assert_eq!(
        UncheckedCheckpoint::parse(b"\xff\n\n").err(),
        Some(ParseError::NotText)
    );
}

#[test]
fn checks_names() {
    let longest = "a".repeat(255);
    assert!(longest.parse::<Origin>().is_ok());
    let longer = "a".repeat(256).parse::<Origin>();
    assert_eq!(longer, Err(InvalidOrigin::TooLong(256)));
    for c in ['+', ' ', '\n', '\t', '\u{a0}', '\u{2003}', '\u{3000}', '\0'] {
        let name = format!("example.org/{c}").parse::<Origin>();
        assert_eq!(name, Err(InvalidOrigin::Forbidden(c)));
    }
}

#[test]
fn reads_its_own_verifier_keys() {
    let (ours, other) = (keys(1), keys_for("example.org/letters", 1));
    let (ours, other) = (ours.public_keys(), other.public_keys());
    let (ed25519, ml_dsa_44) = (ours.ed25519_verifier_key(), ours.ml_dsa_44_verifier_key());
    assert_eq!(
        PublicKeys::from_verifier_keys(&ed25519, &ml_dsa_44).as_ref(),
        Ok(ours)
    );

    let read = PublicKeys::from_verifier_keys;
    assert_eq!(
        read(&ml_dsa_44, &ml_dsa_44),
        Err(InvalidPublicKeys::Ed25519)
    );
    assert_eq!(read(&ed25519, &ed25519), Err(InvalidPublicKeys::MlDsa44));
    let names_differ = read(&ed25519, &other.ml_dsa_44_verifier_key());
    assert_eq!(names_differ, Err(InvalidPublicKeys::DifferentNames));
    // The ID depends on the name, so a key can't be given another name.
    let renamed = ed25519.replace("parcels", "letters");
    assert_eq!(read(&renamed, &ml_dsa_44), Err(InvalidPublicKeys::Ed25519));
}

#[test]
fn never_prints_secret_keys() {
    let printed = format!("{:?}", keys(1));
    let (_, public) = printed.split_once('{').expect("it has fields");
    assert!(
        public.trim_start().starts_with("public: PublicKeys"),
        "{printed}"
    );
    assert!(printed.ends_with(", .. }"), "{printed}");
}

proptest! {
    /// Changing any one byte of a signed checkpoint is always noticed.
    #[test]
    fn a_changed_checkpoint_never_passes(place in any::<prop::sample::Index>(), change in 1_u8..) {
        let keys = keys(1);
        let mut bytes = sign(&keys).into_bytes();
        let place = place.index(bytes.len());
        bytes[place] ^= change;
        if let Ok(parsed) = UncheckedCheckpoint::parse(&bytes) {
            prop_assert!(parsed.check(&[keys.public_keys().clone()]).is_err());
        }
    }

    /// Nor does any one byte of the three lines, which are few among all bytes.
    #[test]
    fn a_changed_body_never_passes(place in any::<prop::sample::Index>(), change in 1_u8..) {
        let keys = keys(1);
        let text = sign(&keys);
        let place = place.index(split(&text).0.len());
        let mut bytes = text.into_bytes();
        bytes[place] ^= change;
        if let Ok(parsed) = UncheckedCheckpoint::parse(&bytes) {
            prop_assert!(parsed.check(&[keys.public_keys().clone()]).is_err());
        }
    }

    #[test]
    fn reading_never_crashes(bytes in prop::collection::vec(any::<u8>(), 0..400)) {
        let _ = UncheckedCheckpoint::parse(&bytes);
    }

    /// The same for text that looks more like a checkpoint.
    #[test]
    fn reading_lookalikes_never_crashes(text in "([a-z+ =—\n0-9]{0,12}\n){0,6}\n(— [a-z]{0,3} [A-Za-z0-9+/=]{0,12}\n){0,4}") {
        let _ = UncheckedCheckpoint::parse(text.as_bytes());
    }
}
