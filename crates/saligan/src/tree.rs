//! The hash tree over a ledger's entries: the Merkle tree of
//! [RFC 6962](https://www.rfc-editor.org/rfc/rfc6962.html), section 2.1, with SHA-256.
//!
//! Each leaf holds one entry's [`Fingerprint`]. A [`TreeHead`] sums up all entries up to some size in
//! 32 bytes. Two kinds of proof can be checked against it, without the other entries:
//!
//! - an [`InclusionProof`] shows that an entry is in the tree;
//! - a [`GrowthProof`] shows that a later tree has every entry of an earlier one, unchanged and in the
//!   same order. RFC 6962 calls it a consistency proof.
//!
//! [`Tree`] makes both. It keeps every hash in memory, about 64 bytes for each entry.
//!
//! ```
//! use saligan::tree::{Fingerprint, Tree};
//!
//! let mut tree = Tree::new();
//! let first = tree.push(&Fingerprint::from_bytes([1; 32]))?;
//! let before = tree.head();
//! tree.push(&Fingerprint::from_bytes([2; 32]))?;
//! let after = tree.head();
//!
//! let proof = tree.latest().prove_inclusion(first)?;
//! after.check_inclusion(first, &Fingerprint::from_bytes([1; 32]), &proof)?;
//!
//! let proof = tree.latest().prove_growth(before.size())?;
//! after.check_growth(&before, &proof)?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::fmt;
use std::num::NonZeroU64;

use sha2::{Digest, Sha256};
use thiserror::Error;

#[cfg(test)]
mod tests;

/// The most entries that a ledger can have: 2^63 − 1.
const MAX_ENTRIES: u64 = i64::MAX.unsigned_abs();

/// An entry's number in its ledger. Entries count from 1, and leaves from 0.
///
/// A number, a [`LeafIndex`] and a [`TreeSize`] are separate types, so that one can't be used as
/// another:
///
/// ```compile_fail,E0308
/// use saligan::tree::{Tree, TreeSize};
///
/// let size: TreeSize = Tree::new().head().size();
/// let _ = Tree::new().latest().prove_inclusion(size);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntryNumber(NonZeroU64);

/// A number that no entry can have: 0, or more than 2^63 − 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[error("no entry can have the number {0}")]
pub struct InvalidEntryNumber(u64);

impl EntryNumber {
    /// Checks a number.
    pub fn new(number: u64) -> Result<Self, InvalidEntryNumber> {
        match NonZeroU64::new(number) {
            Some(valid) if number <= MAX_ENTRIES => Ok(Self(valid)),
            Some(_) | None => Err(InvalidEntryNumber(number)),
        }
    }

    /// The number, from 1 to 2^63 − 1.
    pub fn get(self) -> u64 {
        self.0.get()
    }

    /// The leaf that holds this entry.
    pub fn leaf(self) -> LeafIndex {
        LeafIndex(self.get() - 1)
    }
}

/// A leaf's place in the tree, counted from 0. Entry *n* is leaf *n* − 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LeafIndex(u64);

impl LeafIndex {
    /// The index, from 0 to 2^63 − 2.
    pub fn get(self) -> u64 {
        self.0
    }
}

/// How many entries a tree has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TreeSize(u64);

/// A size that no tree can have: more than 2^63 − 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[error("no tree can have {0} entries")]
pub struct InvalidTreeSize(u64);

impl TreeSize {
    /// The size of a tree without entries.
    pub const EMPTY: Self = Self(0);

    /// Checks a size.
    pub fn new(size: u64) -> Result<Self, InvalidTreeSize> {
        if size > MAX_ENTRIES {
            return Err(InvalidTreeSize(size));
        }
        Ok(Self(size))
    }

    /// The size, from 0 to 2^63 − 1.
    pub fn get(self) -> u64 {
        self.0
    }

    /// Whether a tree of this size has the entry.
    pub fn includes(self, entry: EntryNumber) -> bool {
        entry.get() <= self.0
    }
}

/// An entry's fingerprint. This type doesn't say how it is made, and takes any 32 bytes.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Fingerprint([u8; 32]);

impl Fingerprint {
    /// Takes the fingerprint's 32 bytes.
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// The fingerprint's 32 bytes.
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl fmt::Debug for Fingerprint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_hex(f, "Fingerprint", &self.0)
    }
}

/// The hash at the top of a tree. It depends on every entry and on their order.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct RootHash([u8; 32]);

impl RootHash {
    /// Takes the hash's 32 bytes.
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// The hash's 32 bytes.
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// The root of a tree without entries, which is the SHA-256 hash of nothing.
    fn of_nothing() -> Self {
        Self(Sha256::digest([]).into())
    }
}

impl fmt::Debug for RootHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_hex(f, "RootHash", &self.0)
    }
}

/// A hash inside the tree: of one leaf, or of everything below a node.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeHash([u8; 32]);

impl NodeHash {
    /// Takes the hash's 32 bytes.
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// The hash's 32 bytes.
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// The hash of a leaf. The first byte keeps leaves and nodes apart.
    fn of_leaf(data: &[u8]) -> Self {
        let mut hasher = Sha256::new();
        hasher.update([0x00]);
        hasher.update(data);
        Self(hasher.finalize().into())
    }

    /// The hash of a node with these two below it.
    fn of_node(left: Self, right: Self) -> Self {
        let mut hasher = Sha256::new();
        hasher.update([0x01]);
        hasher.update(left.0);
        hasher.update(right.0);
        Self(hasher.finalize().into())
    }

    /// Whether this is the hash at the top.
    fn is_root(self, root: RootHash) -> bool {
        self.0 == root.0
    }
}

impl fmt::Debug for NodeHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_hex(f, "NodeHash", &self.0)
    }
}

fn write_hex(f: &mut fmt::Formatter<'_>, name: &str, bytes: &[u8]) -> fmt::Result {
    write!(f, "{name}(")?;
    for byte in bytes {
        write!(f, "{byte:02x}")?;
    }
    write!(f, ")")
}

/// Proof that an entry is in a tree. [`TreeHead::check_inclusion`] checks it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InclusionProof(Vec<NodeHash>);

impl InclusionProof {
    /// Takes the proof's hashes, in the order of RFC 6962. They prove nothing until they're checked.
    pub fn from_hashes(hashes: Vec<NodeHash>) -> Self {
        Self(hashes)
    }

    /// The proof's hashes, in the order of RFC 6962.
    pub fn hashes(&self) -> &[NodeHash] {
        &self.0
    }
}

/// Proof that one tree only grew from another. [`TreeHead::check_growth`] checks it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrowthProof(Vec<NodeHash>);

impl GrowthProof {
    /// Takes the proof's hashes, in the order of RFC 6962. They prove nothing until they're checked.
    pub fn from_hashes(hashes: Vec<NodeHash>) -> Self {
        Self(hashes)
    }

    /// The proof's hashes, in the order of RFC 6962.
    pub fn hashes(&self) -> &[NodeHash] {
        &self.0
    }
}

/// A tree's size and root hash.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TreeHead {
    size: TreeSize,
    root: RootHash,
}

/// A head that says it has no entries, with a root hash that only a tree with entries can have.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[error("a tree without entries can't have this root hash")]
pub struct NotTheEmptyRoot;

/// Why an entry wasn't shown to be in a tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum InclusionError {
    /// The tree is too small to have the entry.
    #[error("the tree has {} entries, so it has no entry {}", size.get(), entry.get())]
    BeyondTree {
        /// The entry's number.
        entry: EntryNumber,
        /// The tree's size.
        size: TreeSize,
    },
    /// The entry, its number, the proof and the tree don't belong together.
    #[error("the proof doesn't lead from this entry to the root hash")]
    Mismatch,
}

/// Why a tree wasn't shown to have grown from another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum GrowthError {
    /// The later tree has fewer entries than the earlier one.
    #[error("the tree shrank from {} entries to {}", earlier.get(), later.get())]
    Shrank {
        /// The earlier tree's size.
        earlier: TreeSize,
        /// The later tree's size.
        later: TreeSize,
    },
    /// The trees have the same size and different entries, or the proof doesn't belong to them.
    #[error("the proof doesn't lead from the earlier root hash to the later one")]
    Mismatch,
}

impl TreeHead {
    /// Puts a size and a root hash together. Only a tree without entries has a root hash that is known
    /// beforehand, so that is all this can check.
    pub fn new(size: TreeSize, root: RootHash) -> Result<Self, NotTheEmptyRoot> {
        if size == TreeSize::EMPTY && root != RootHash::of_nothing() {
            return Err(NotTheEmptyRoot);
        }
        Ok(Self { size, root })
    }

    /// How many entries the tree has.
    pub fn size(&self) -> TreeSize {
        self.size
    }

    /// The tree's root hash.
    pub fn root(&self) -> RootHash {
        self.root
    }

    /// Checks that the tree has this fingerprint as this entry.
    pub fn check_inclusion(
        &self,
        entry: EntryNumber,
        fingerprint: &Fingerprint,
        proof: &InclusionProof,
    ) -> Result<(), InclusionError> {
        self.check_leaf(entry, NodeHash::of_leaf(fingerprint.as_bytes()), proof)
    }

    /// The steps of RFC 9162, section 2.1.3.2. Its tree is the same as the one of RFC 6962, which
    /// doesn't say how to check a proof.
    fn check_leaf(
        &self,
        entry: EntryNumber,
        leaf: NodeHash,
        proof: &InclusionProof,
    ) -> Result<(), InclusionError> {
        if !self.size.includes(entry) {
            return Err(InclusionError::BeyondTree {
                entry,
                size: self.size,
            });
        }
        let mut path = Path {
            node: entry.leaf().get(),
            last: self.size.get() - 1,
        };
        let mut hash = leaf;
        for &sibling in proof.hashes() {
            hash = match path.climb() {
                Some(Side::Left) => NodeHash::of_node(sibling, hash),
                Some(Side::Right) => NodeHash::of_node(hash, sibling),
                None => return Err(InclusionError::Mismatch),
            };
        }
        if !path.is_at_top() || !hash.is_root(self.root) {
            return Err(InclusionError::Mismatch);
        }
        Ok(())
    }

    /// Checks that this tree has every entry of an earlier one, unchanged and in the same order.
    ///
    /// The proof is empty if the earlier tree is empty or has the same size. Every tree has grown from
    /// an empty one.
    ///
    /// The steps are those of RFC 9162, section 2.1.4.2.
    pub fn check_growth(&self, earlier: &Self, proof: &GrowthProof) -> Result<(), GrowthError> {
        if earlier.size > self.size {
            return Err(GrowthError::Shrank {
                earlier: earlier.size,
                later: self.size,
            });
        }
        if earlier.size == self.size || earlier.size == TreeSize::EMPTY {
            let same = earlier.size == TreeSize::EMPTY || earlier.root == self.root;
            return if same && proof.hashes().is_empty() {
                Ok(())
            } else {
                Err(GrowthError::Mismatch)
            };
        }

        // Start at the largest full subtree that ends where the earlier tree ends. If that is the whole
        // earlier tree, its hash is known and the proof leaves it out.
        let mut path = Path {
            node: earlier.size.get() - 1,
            last: self.size.get() - 1,
        };
        path.skip_while_right();
        let (start, rest) = if earlier.size.get().is_power_of_two() {
            (NodeHash(earlier.root.0), proof.hashes())
        } else {
            let Some((&first, rest)) = proof.hashes().split_first() else {
                return Err(GrowthError::Mismatch);
            };
            (first, rest)
        };

        let mut in_earlier = start;
        let mut in_later = start;
        for &sibling in rest {
            match path.climb() {
                Some(Side::Left) => {
                    in_earlier = NodeHash::of_node(sibling, in_earlier);
                    in_later = NodeHash::of_node(sibling, in_later);
                }
                // What is to the right was added after the earlier tree.
                Some(Side::Right) => in_later = NodeHash::of_node(in_later, sibling),
                None => return Err(GrowthError::Mismatch),
            }
        }
        if !path.is_at_top() || !in_earlier.is_root(earlier.root) || !in_later.is_root(self.root) {
            return Err(GrowthError::Mismatch);
        }
        Ok(())
    }
}

/// The side that a proof's next hash is on.
enum Side {
    Left,
    Right,
}

/// A place in the tree, on the way up from a leaf to the root.
struct Path {
    /// The node's index on its level.
    node: u64,
    /// The index of the last node on that level.
    last: u64,
}

impl Path {
    fn is_at_top(&self) -> bool {
        self.last == 0
    }

    fn up(&mut self) {
        self.node >>= 1;
        self.last >>= 1;
    }

    /// Goes up for as long as the node is the right one of two.
    fn skip_while_right(&mut self) {
        while self.node & 1 == 1 {
            self.up();
        }
    }

    /// Goes up past the next hash of a proof, and says which side it's on. There is none at the top.
    fn climb(&mut self) -> Option<Side> {
        if self.is_at_top() {
            return None;
        }
        let side = if self.node & 1 == 1 || self.node == self.last {
            // The last node may have nothing beside it on some levels. A proof has no hash for those.
            while self.node & 1 == 0 && self.node != 0 {
                self.up();
            }
            Side::Left
        } else {
            Side::Right
        };
        self.up();
        Some(side)
    }
}

/// A tree that entries are added to. It can't remove or change one.
#[derive(Clone, Debug, Default)]
pub struct Tree {
    /// The hashes of all full subtrees. `levels[h][i]` covers the 2^h leaves from leaf i × 2^h.
    levels: Vec<Vec<NodeHash>>,
}

/// The tree already has 2^63 − 1 entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[error("the tree is full")]
pub struct TreeFull;

/// A size that is larger than the tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[error("the tree has {} entries, which is fewer than {}", actual.get(), asked.get())]
pub struct NotThatLarge {
    /// The size that was asked for.
    pub asked: TreeSize,
    /// The size that the tree has.
    pub actual: TreeSize,
}

/// An entry that the tree doesn't have.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[error("the tree has {} entries, so it has no entry {}", size.get(), entry.get())]
pub struct NoSuchEntry {
    /// The entry's number.
    pub entry: EntryNumber,
    /// The tree's size.
    pub size: TreeSize,
}

impl Tree {
    /// A tree without entries.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds the next entry, and returns its number.
    pub fn push(&mut self, fingerprint: &Fingerprint) -> Result<EntryNumber, TreeFull> {
        self.push_leaf(NodeHash::of_leaf(fingerprint.as_bytes()))
    }

    fn push_leaf(&mut self, leaf: NodeHash) -> Result<EntryNumber, TreeFull> {
        let entry = EntryNumber::new(self.size().get() + 1).map_err(|_| TreeFull)?;
        let mut hash = leaf;
        for level in &mut self.levels {
            level.push(hash);
            // Two full subtrees side by side make a full one on the next level.
            let ([.., [left, right]], []) = level.as_chunks::<2>() else {
                return Ok(entry);
            };
            hash = NodeHash::of_node(*left, *right);
        }
        self.levels.push(vec![hash]);
        Ok(entry)
    }

    /// How many entries the tree has.
    pub fn size(&self) -> TreeSize {
        // A list in memory never has more than 2^63 − 1 elements.
        TreeSize(self.levels.first().map_or(0, |leaves| leaves.len() as u64))
    }

    /// The tree's size and root hash.
    pub fn head(&self) -> TreeHead {
        self.latest().head()
    }

    /// The whole tree, to make proofs from.
    pub fn latest(&self) -> TreeView<'_> {
        TreeView {
            tree: self,
            size: self.size(),
        }
    }

    /// The tree as it was when it had this many entries.
    pub fn at(&self, size: TreeSize) -> Result<TreeView<'_>, NotThatLarge> {
        if size > self.size() {
            return Err(NotThatLarge {
                asked: size,
                actual: self.size(),
            });
        }
        Ok(TreeView { tree: self, size })
    }
}

/// A tree at one size, which the [`Tree`] behind it has reached. It makes the proofs for that size.
#[derive(Clone, Copy, Debug)]
pub struct TreeView<'a> {
    tree: &'a Tree,
    size: TreeSize,
}

impl TreeView<'_> {
    /// The size and root hash.
    pub fn head(&self) -> TreeHead {
        let root = match Span::whole(self.size) {
            Some(span) => RootHash(self.hash(span).0),
            None => RootHash::of_nothing(),
        };
        TreeHead {
            size: self.size,
            root,
        }
    }

    /// Proves that an entry is in the tree at this size.
    pub fn prove_inclusion(&self, entry: EntryNumber) -> Result<InclusionProof, NoSuchEntry> {
        let (Some(mut span), true) = (Span::whole(self.size), self.size.includes(entry)) else {
            return Err(NoSuchEntry {
                entry,
                size: self.size,
            });
        };
        let leaf = entry.leaf().get();
        let mut hashes = Vec::new();
        while let Some((left, right)) = span.split() {
            let sibling;
            (span, sibling) = if leaf < right.start {
                (left, right)
            } else {
                (right, left)
            };
            hashes.push(self.hash(sibling));
        }
        hashes.reverse();
        Ok(InclusionProof(hashes))
    }

    /// Proves that the tree at this size grew from the same tree at an earlier size.
    pub fn prove_growth(&self, earlier: TreeSize) -> Result<GrowthProof, NotThatLarge> {
        if earlier > self.size {
            return Err(NotThatLarge {
                asked: earlier,
                actual: self.size,
            });
        }
        let (Some(mut span), false) = (Span::whole(self.size), earlier == TreeSize::EMPTY) else {
            return Ok(GrowthProof(Vec::new()));
        };
        let mut hashes = Vec::new();
        // Go down to the subtree that ends where the earlier tree ends.
        while span.end() != earlier.get() {
            let Some((left, right)) = span.split() else {
                break;
            };
            let sibling;
            (span, sibling) = if earlier.get() <= right.start {
                (left, right)
            } else {
                (right, left)
            };
            hashes.push(self.hash(sibling));
        }
        // If it is the whole earlier tree, whoever checks the proof has its hash already.
        if span.start != 0 {
            hashes.push(self.hash(span));
        }
        hashes.reverse();
        Ok(GrowthProof(hashes))
    }

    /// The hash of a subtree. `span` lies within the tree.
    fn hash(&self, span: Span) -> NodeHash {
        if span.len.is_power_of_two() {
            let height = span.len.trailing_zeros();
            // Both fit in memory, because the tree has that many hashes there.
            return self.tree.levels[height as usize][(span.start >> height) as usize];
        }
        match span.split() {
            Some((left, right)) => NodeHash::of_node(self.hash(left), self.hash(right)),
            None => unreachable!("one leaf is a power of two"),
        }
    }
}

/// The leaves below one node: `len` of them from `start`, and at least one.
#[derive(Clone, Copy)]
struct Span {
    start: u64,
    len: u64,
}

impl Span {
    fn whole(size: TreeSize) -> Option<Self> {
        (size != TreeSize::EMPTY).then_some(Self {
            start: 0,
            len: size.get(),
        })
    }

    fn end(self) -> u64 {
        self.start + self.len
    }

    /// The two nodes below this one. The left one has the largest power of two that is less than `len`.
    fn split(self) -> Option<(Self, Self)> {
        if self.len == 1 {
            return None;
        }
        let left = self.len.next_power_of_two() / 2;
        Some((
            Self {
                start: self.start,
                len: left,
            },
            Self {
                start: self.start + left,
                len: self.len - left,
            },
        ))
    }
}
