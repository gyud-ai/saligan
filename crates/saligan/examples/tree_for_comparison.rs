//! Prints root hashes and proofs of a made-up tree at every size up to 100 entries, so that another
//! project's tool can work them out too. `interop/tree_test.go` does that.
//!
//! Each line is one of these, with hashes in hex and a proof's hashes separated by commas:
//!
//! ```text
//! root <size> <root hash>
//! inclusion <entry> <size> <proof>
//! growth <earlier size> <later size> <proof>
//! ```

use std::error::Error;
use std::io::{self, BufWriter, Write};

use saligan::tree::{EntryNumber, Fingerprint, NodeHash, Tree, TreeSize};
use sha2::{Digest, Sha256};

const ENTRIES: u64 = 100;

fn main() -> Result<(), Box<dyn Error>> {
    let mut out = BufWriter::new(io::stdout().lock());
    let mut tree = Tree::new();
    writeln!(out, "root 0 {}", hex(tree.head().root().as_bytes()))?;
    for size in 1..=ENTRIES {
        let fingerprint = Sha256::digest(size.to_be_bytes());
        tree.push(&Fingerprint::from_bytes(fingerprint.into()))?;
        let view = tree.latest();
        writeln!(out, "root {size} {}", hex(view.head().root().as_bytes()))?;
        for number in 1..=size {
            let proof = view.prove_inclusion(EntryNumber::new(number)?)?;
            writeln!(out, "inclusion {number} {size} {}", list(proof.hashes()))?;
            let proof = view.prove_growth(TreeSize::new(number)?)?;
            writeln!(out, "growth {number} {size} {}", list(proof.hashes()))?;
        }
    }
    out.flush()?;
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn list(hashes: &[NodeHash]) -> String {
    let hashes: Vec<_> = hashes.iter().map(|hash| hex(hash.as_bytes())).collect();
    hashes.join(",")
}
