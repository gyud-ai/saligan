use base64ct::{Base64, Encoding};
use proptest::prelude::*;
use serde::Deserialize;

use super::*;

/// The leaves of the tree that the published examples are about.
const LEAVES: [&[u8]; 8] = [
    b"",
    b"\x00",
    b"\x10",
    b"\x20\x21",
    b"\x30\x31",
    b"\x40\x41\x42\x43",
    b"\x50\x51\x52\x53\x54\x55\x56\x57",
    b"\x60\x61\x62\x63\x64\x65\x66\x67\x68\x69\x6a\x6b\x6c\x6d\x6e\x6f",
];

/// A made-up fingerprint for entry `n`.
fn fingerprint(n: u64) -> Fingerprint {
    Fingerprint(Sha256::digest(n.to_be_bytes()).into())
}

fn tree_of(entries: u64) -> Tree {
    let mut tree = Tree::new();
    for n in 1..=entries {
        assert_eq!(tree.push(&fingerprint(n)), Ok(entry(n)));
    }
    tree
}

fn entry(n: u64) -> EntryNumber {
    EntryNumber::new(n).expect("the tests use valid numbers")
}

fn size(n: u64) -> TreeSize {
    TreeSize::new(n).expect("the tests use valid sizes")
}

fn at(tree: &Tree, n: u64) -> TreeView<'_> {
    tree.at(size(n))
        .expect("the tests ask for sizes that the tree has")
}

/// RFC 6962's own definition, which keeps nothing and starts over each time.
fn root_by_definition(leaves: &[NodeHash]) -> NodeHash {
    match leaves {
        [] => NodeHash(RootHash::of_nothing().0),
        [leaf] => *leaf,
        [..] => {
            let mut k = 1;
            while k * 2 < leaves.len() {
                k *= 2;
            }
            let (left, right) = leaves.split_at(k);
            NodeHash::of_node(root_by_definition(left), root_by_definition(right))
        }
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The values are from `rfc6962_test.go` in transparency-dev/merkle.
#[test]
fn hashes_leaves_as_others_do() {
    let empty = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    assert_eq!(hex(Tree::new().head().root().as_bytes()), empty);
    let empty_leaf = "6e340b9cffb37a989ca544e6bb780a2c78901d3fb33738768511a30617afa01d";
    assert_eq!(hex(&NodeHash::of_leaf(b"").0), empty_leaf);
    let leaf = "395aa064aa4c29f7010acfe3f25db9485bbd4b91897b6ad7ad547639252b4d56";
    assert_eq!(hex(&NodeHash::of_leaf(b"L123456").0), leaf);
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct InclusionExample {
    file: String,
    leaf_idx: u64,
    tree_size: u64,
    root: String,
    leaf_hash: String,
    proof: Option<Vec<String>>,
    want_err: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GrowthExample {
    file: String,
    size1: u64,
    size2: u64,
    root1: String,
    root2: String,
    proof: Option<Vec<String>>,
    want_err: bool,
}

fn inclusion_examples() -> Vec<InclusionExample> {
    let examples: Vec<_> =
        serde_json::from_str(include_str!("../../testdata/merkle/inclusion.json"))
            .expect("the file is valid");
    assert_eq!(examples.len(), 98);
    examples
}

fn growth_examples() -> Vec<GrowthExample> {
    let examples: Vec<_> =
        serde_json::from_str(include_str!("../../testdata/merkle/consistency.json"))
            .expect("the file is valid");
    assert_eq!(examples.len(), 98);
    examples
}

fn decode(text: &str) -> Option<[u8; 32]> {
    Base64::decode_vec(text).ok()?.try_into().ok()
}

fn decode_all(proof: &Option<Vec<String>>) -> Option<Vec<NodeHash>> {
    proof
        .iter()
        .flatten()
        .map(|hash| decode(hash).map(NodeHash))
        .collect()
}

fn head(n: u64, root: &str) -> Option<TreeHead> {
    TreeHead::new(TreeSize::new(n).ok()?, RootHash(decode(root)?)).ok()
}

impl InclusionExample {
    fn is_accepted(&self) -> Option<()> {
        let head = head(self.tree_size, &self.root)?;
        let entry = EntryNumber::new(self.leaf_idx.checked_add(1)?).ok()?;
        let leaf = NodeHash(decode(&self.leaf_hash)?);
        let proof = InclusionProof(decode_all(&self.proof)?);
        head.check_leaf(entry, leaf, &proof).ok()
    }
}

impl GrowthExample {
    fn is_accepted(&self) -> Option<()> {
        let earlier = head(self.size1, &self.root1)?;
        let later = head(self.size2, &self.root2)?;
        let proof = GrowthProof(decode_all(&self.proof)?);
        later.check_growth(&earlier, &proof).ok()
    }
}

#[test]
fn judges_the_published_inclusion_proofs_as_others_do() {
    for example in inclusion_examples() {
        let accepted = example.is_accepted().is_some();
        assert_eq!(accepted, !example.want_err, "{}", example.file);
    }
}

#[test]
fn judges_the_published_growth_proofs_as_others_do() {
    for example in growth_examples() {
        // This one is meant to pass, but its root hashes have 12 bytes, and ours always have 32.
        if example.file == "consistency/additional/sizes-are-equal-one-and-proof-is-empty.json" {
            assert_eq!(decode(&example.root1), None);
            continue;
        }
        let accepted = example.is_accepted().is_some();
        assert_eq!(accepted, !example.want_err, "{}", example.file);
    }
}

/// Five examples of each kind are good proofs from one tree of eight leaves. Ours must be the same.
#[test]
fn makes_the_published_proofs() {
    let mut tree = Tree::new();
    for leaf in LEAVES {
        assert!(tree.push_leaf(NodeHash::of_leaf(leaf)).is_ok());
    }

    let mut made = 0;
    for example in inclusion_examples() {
        if example.file.ends_with("happy-path.json") {
            let view = at(&tree, example.tree_size);
            assert_eq!(Some(view.head()), head(example.tree_size, &example.root));
            let proof = view.prove_inclusion(entry(example.leaf_idx + 1)).ok();
            let expected = decode_all(&example.proof).map(InclusionProof);
            assert_eq!(proof, expected, "{}", example.file);
            made += 1;
        }
    }
    assert_eq!(made, 5);

    let mut made = 0;
    for example in growth_examples() {
        if example.file.ends_with("happy-path.json") {
            let proof = at(&tree, example.size2)
                .prove_growth(size(example.size1))
                .ok();
            let expected = decode_all(&example.proof).map(GrowthProof);
            assert_eq!(proof, expected, "{}", example.file);
            made += 1;
        }
    }
    assert_eq!(made, 5);
}

#[test]
fn every_root_up_to_130_entries_follows_the_definition() {
    let tree = tree_of(130);
    for n in 0..=130 {
        let leaves: Vec<_> = (1..=n)
            .map(|n| NodeHash::of_leaf(fingerprint(n).as_bytes()))
            .collect();
        let root = at(&tree, n).head().root();
        assert!(root_by_definition(&leaves).is_root(root), "at size {n}");
    }
}

/// Every entry of every tree up to 40 entries, tried as every other entry of that tree.
#[test]
fn an_inclusion_proof_fits_one_entry_only() {
    let tree = tree_of(40);
    for n in 1..=40 {
        let view = at(&tree, n);
        for proved in 1..=n {
            let proof = view
                .prove_inclusion(entry(proved))
                .expect("the tree has this entry");
            for number in 1..=n {
                let result =
                    view.head()
                        .check_inclusion(entry(number), &fingerprint(proved), &proof);
                assert_eq!(
                    result.is_ok(),
                    number == proved,
                    "{proved} as {number} of {n}"
                );
            }
        }
    }
}

/// Every pair of sizes up to 40 entries.
#[test]
fn a_growth_proof_shows_growth_one_way_only() {
    let tree = tree_of(40);
    for n in 0..=40 {
        let later = at(&tree, n);
        for m in 0..=n {
            let earlier = at(&tree, m).head();
            let proof = later
                .prove_growth(size(m))
                .expect("the tree was this small once");
            assert_eq!(later.head().check_growth(&earlier, &proof), Ok(()));
            if m < n {
                assert_eq!(
                    earlier.check_growth(&later.head(), &proof),
                    Err(GrowthError::Shrank {
                        earlier: size(n),
                        later: size(m)
                    })
                );
            }
        }
    }
}

#[test]
fn refuses_what_the_tree_does_not_have() {
    let tree = tree_of(3);
    let beyond = NotThatLarge {
        asked: size(4),
        actual: size(3),
    };
    assert_eq!(tree.at(size(4)).err(), Some(beyond));
    assert_eq!(tree.latest().prove_growth(size(4)), Err(beyond));
    let missing = NoSuchEntry {
        entry: entry(4),
        size: size(3),
    };
    assert_eq!(tree.latest().prove_inclusion(entry(4)), Err(missing));
    assert!(Tree::new().latest().prove_inclusion(entry(1)).is_err());
    let proof = InclusionProof(Vec::new());
    assert_eq!(
        tree.head()
            .check_inclusion(entry(4), &fingerprint(4), &proof),
        Err(InclusionError::BeyondTree {
            entry: entry(4),
            size: size(3)
        })
    );
}

#[test]
fn checks_numbers_at_their_limits() {
    assert_eq!(EntryNumber::new(0), Err(InvalidEntryNumber(0)));
    assert_eq!(EntryNumber::new(1).map(|n| n.leaf().get()), Ok(0));
    assert!(EntryNumber::new(MAX_ENTRIES).is_ok());
    assert!(EntryNumber::new(MAX_ENTRIES + 1).is_err());
    assert!(TreeSize::new(MAX_ENTRIES).is_ok());
    assert!(TreeSize::new(MAX_ENTRIES + 1).is_err());
    let head = TreeHead::new(TreeSize::EMPTY, RootHash([0; 32]));
    assert_eq!(head, Err(NotTheEmptyRoot));
}

/// Made-up proofs of any length end in a refusal, also in the largest tree.
#[test]
fn the_largest_tree_can_be_checked() {
    let later = TreeHead::new(size(MAX_ENTRIES), RootHash([7; 32])).expect("it isn't empty");
    let earlier = TreeHead::new(size(MAX_ENTRIES - 1), RootHash([8; 32])).expect("it isn't empty");
    for len in [0, 1, 62, 63, 64, 1000] {
        let hashes = vec![NodeHash([9; 32]); len];
        for number in [1, MAX_ENTRIES / 2, MAX_ENTRIES] {
            let proof = InclusionProof(hashes.clone());
            let result = later.check_inclusion(entry(number), &fingerprint(1), &proof);
            assert_eq!(result, Err(InclusionError::Mismatch));
        }
        let result = later.check_growth(&earlier, &GrowthProof(hashes));
        assert_eq!(result, Err(GrowthError::Mismatch));
    }
}

/// What someone might do to the entries that an earlier head already covers.
#[derive(Clone, Copy, Debug)]
enum Tampering {
    Change,
    Remove,
    Insert,
    SwapWithNext,
}

fn tampering() -> impl Strategy<Value = Tampering> {
    prop_oneof![
        Just(Tampering::Change),
        Just(Tampering::Remove),
        Just(Tampering::Insert),
        Just(Tampering::SwapWithNext),
    ]
}

proptest! {
    #[test]
    fn a_changed_past_never_passes(
        covered in 1_usize..200,
        added in 1_usize..200,
        place in any::<prop::sample::Index>(),
        tampering in tampering(),
    ) {
        let original = tree_of(covered as u64);
        let mut entries: Vec<_> = (1..=(covered + added) as u64).map(fingerprint).collect();
        let place = place.index(covered);
        let other = fingerprint(1_000);
        match tampering {
            Tampering::Change => entries[place] = other,
            Tampering::Remove => drop(entries.remove(place)),
            Tampering::Insert => entries.insert(place, other),
            Tampering::SwapWithNext => entries.swap(place, place + 1),
        }
        let mut changed = Tree::new();
        for fingerprint in &entries {
            prop_assert!(changed.push(fingerprint).is_ok());
        }

        let proof = changed
            .latest()
            .prove_growth(original.size())
            .expect("the changed tree isn't smaller");
        prop_assert_eq!(
            changed.head().check_growth(&original.head(), &proof),
            Err(GrowthError::Mismatch)
        );
    }

    #[test]
    fn a_damaged_proof_never_passes(
        later in 2_usize..300,
        number in any::<prop::sample::Index>(),
        place in any::<prop::sample::Index>(),
        bit in 0_usize..256,
    ) {
        let tree = tree_of(later as u64);
        let number = number.index(later - 1) as u64 + 1;
        let earlier = at(&tree, number).head();
        let growth = tree
            .latest()
            .prove_growth(size(number))
            .expect("the tree was this small once");
        for damaged in damage(growth.hashes(), place, bit) {
            let proof = GrowthProof(damaged);
            prop_assert!(tree.head().check_growth(&earlier, &proof).is_err());
        }

        let inclusion = tree
            .latest()
            .prove_inclusion(entry(number))
            .expect("the tree has this entry");
        for damaged in damage(inclusion.hashes(), place, bit) {
            let proof = InclusionProof(damaged);
            let result = tree
                .head()
                .check_inclusion(entry(number), &fingerprint(number), &proof);
            prop_assert!(result.is_err());
        }
    }
}

/// The proof with one bit changed, with a hash missing, and with one too many at either end.
fn damage(proof: &[NodeHash], place: prop::sample::Index, bit: usize) -> [Vec<NodeHash>; 4] {
    let place = place.index(proof.len());
    let mut flipped = proof.to_vec();
    flipped[place].0[bit / 8] ^= 1 << (bit % 8);
    let mut shorter = proof.to_vec();
    shorter.remove(place);
    let mut longer = proof.to_vec();
    longer.push(proof[place]);
    let mut longer_in_front = proof.to_vec();
    longer_in_front.insert(0, proof[place]);
    [flipped, shorter, longer, longer_in_front]
}
