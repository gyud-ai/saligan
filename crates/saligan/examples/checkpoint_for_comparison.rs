//! Exchanges made-up checkpoints with another project's tool. `interop/checkpoint_test.go` does the
//! other half with Torchwood.
//!
//! - `write <folder>` signs a checkpoint and saves it with its public keys, for the other tool to read.
//! - `read <folder>` checks the checkpoint that the other tool saved.
//!
//! The keys are random, and the secret ones are never saved.

use std::error::Error;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use std::{env, fs};

use saligan::checkpoint::{PublicKeys, SecretKeys, SigningTime, UncheckedCheckpoint};
use saligan::tree::{Fingerprint, Tree, TreeHead};

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<_> = env::args().skip(1).collect();
    let [command, folder] = arguments.as_slice() else {
        return Err("say `write` or `read`, and then a folder".into());
    };
    match command.as_str() {
        "write" => write(Path::new(folder)),
        "read" => read(Path::new(folder)),
        other => Err(format!("there is no command {other:?}").into()),
    }
}

/// Entry *n* of this tree has the fingerprint *n*, *n*, and so on.
fn head() -> Result<TreeHead, Box<dyn Error>> {
    let mut tree = Tree::new();
    for n in 1..=5 {
        tree.push(&Fingerprint::from_bytes([n; 32]))?;
    }
    Ok(tree.head())
}

fn write(folder: &Path) -> Result<(), Box<dyn Error>> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let keys = SecretKeys::generate("example.org/from-saligan".parse()?)?;
    let signed = keys.sign(head()?, SigningTime::from_unix_seconds(now)?)?;
    let public = keys.public_keys();
    fs::write(folder.join("saligan-checkpoint.txt"), signed.as_str())?;
    fs::write(
        folder.join("saligan-ed25519.txt"),
        public.ed25519_verifier_key(),
    )?;
    fs::write(
        folder.join("saligan-ml-dsa-44.txt"),
        public.ml_dsa_44_verifier_key(),
    )?;
    Ok(())
}

fn read(folder: &Path) -> Result<(), Box<dyn Error>> {
    let keys = PublicKeys::from_verifier_keys(
        &fs::read_to_string(folder.join("torchwood-ed25519.txt"))?,
        &fs::read_to_string(folder.join("torchwood-ml-dsa-44.txt"))?,
    )?;
    let text = fs::read(folder.join("torchwood-checkpoint.txt"))?;
    let checked = UncheckedCheckpoint::parse(&text)?.check(&[keys])?;
    if checked.head() != head()? {
        return Err("the checkpoint is for another tree".into());
    }
    println!(
        "Saligan accepts the checkpoint that Torchwood signed for {}.",
        checked.origin()
    );
    Ok(())
}
