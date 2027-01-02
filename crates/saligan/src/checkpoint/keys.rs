//! The server's keys, and the two signatures that they make.
//!
//! This is the only part that uses a library for signatures, so that it can be replaced.

use std::fmt;

use aws_lc_rs::signature::{
    ED25519, Ed25519KeyPair, KeyPair, ML_DSA_44, ML_DSA_44_SIGNING, PqdsaKeyPair, UnparsedPublicKey,
};
use base64ct::{Base64, Encoding};
use sha2::{Digest, Sha256};
use thiserror::Error;

use super::{Body, CheckError, Origin, SignatureLine, SignedCheckpoint, SigningTime, decode};
use crate::tree::TreeHead;

/// The byte for an Ed25519 signature by the log, in C2SP's signed-note.
const ED25519_TYPE: u8 = 0x01;
/// The byte for an ML-DSA-44 cosignature of a checkpoint, in C2SP's signed-note.
const ML_DSA_44_TYPE: u8 = 0x06;

const ED25519_KEY_LEN: usize = 32;
const ML_DSA_44_KEY_LEN: usize = 1312;
const ML_DSA_44_SIGNATURE_LEN: usize = 2420;

/// A pair of secret keys, one of each kind, for the checkpoints of one ledger.
///
/// The keys must sign nothing else.
pub struct SecretKeys {
    ed25519: Ed25519KeyPair,
    ml_dsa_44: PqdsaKeyPair,
    public: PublicKeys,
}

impl fmt::Debug for SecretKeys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SecretKeys")
            .field("public", &self.public)
            .finish_non_exhaustive()
    }
}

/// The library for signatures couldn't make keys or sign.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum KeyError {
    /// It couldn't make the keys.
    #[error("the keys couldn't be made")]
    Create,
    /// It couldn't sign.
    #[error("the checkpoint couldn't be signed")]
    Sign,
}

impl SecretKeys {
    /// Makes a new pair of random keys.
    pub fn generate(origin: Origin) -> Result<Self, KeyError> {
        let ed25519 = Ed25519KeyPair::generate().map_err(|_| KeyError::Create)?;
        let ml_dsa_44 = PqdsaKeyPair::generate(&ML_DSA_44_SIGNING).map_err(|_| KeyError::Create)?;
        Self::new(origin, ed25519, ml_dsa_44)
    }

    /// Makes the pair that belongs to two secret seeds. They must be random, and differ from each other.
    pub fn from_seeds(
        origin: Origin,
        ed25519: &[u8; 32],
        ml_dsa_44: &[u8; 32],
    ) -> Result<Self, KeyError> {
        let ed25519 = Ed25519KeyPair::from_seed_unchecked(ed25519).map_err(|_| KeyError::Create)?;
        let ml_dsa_44 =
            PqdsaKeyPair::from_seed(&ML_DSA_44_SIGNING, ml_dsa_44).map_err(|_| KeyError::Create)?;
        Self::new(origin, ed25519, ml_dsa_44)
    }

    fn new(
        origin: Origin,
        ed25519: Ed25519KeyPair,
        ml_dsa_44: PqdsaKeyPair,
    ) -> Result<Self, KeyError> {
        let (Ok(ed25519_key), Ok(ml_dsa_44_key)) = (
            ed25519.public_key().as_ref().try_into(),
            ml_dsa_44.public_key().as_ref().to_vec().try_into(),
        ) else {
            return Err(KeyError::Create);
        };
        let public = PublicKeys::new(origin, ed25519_key, ml_dsa_44_key);
        Ok(Self {
            ed25519,
            ml_dsa_44,
            public,
        })
    }

    /// The public keys, for those who check.
    pub fn public_keys(&self) -> &PublicKeys {
        &self.public
    }

    /// Signs a checkpoint with both keys.
    ///
    /// **This doesn't check that the ledger only grew** since the last checkpoint. C2SP forbids a log to
    /// sign two that contradict each other, so the caller has to make sure first. The time has to be
    /// the current one.
    pub fn sign(&self, head: TreeHead, time: SigningTime) -> Result<SignedCheckpoint, KeyError> {
        let body = Body {
            origin: self.public.origin.clone(),
            head,
        };
        let mut text = body.text();

        let ed25519 = self
            .ed25519
            .try_sign(text.as_bytes())
            .map_err(|_| KeyError::Sign)?;
        let ed25519 = SignatureLine {
            name: (&body.origin).into(),
            key_id: self.public.ed25519_id,
            signature: ed25519.as_ref().to_vec(),
        };

        // The line holds the time, and then the signature.
        let mut signature = time.as_unix_seconds().to_be_bytes().to_vec();
        let start = signature.len();
        signature.resize(start + ML_DSA_44_SIGNATURE_LEN, 0);
        match self
            .ml_dsa_44
            .sign(&cosigned_message(&body, time), &mut signature[start..])
        {
            Ok(ML_DSA_44_SIGNATURE_LEN) => {}
            Ok(_) | Err(_) => return Err(KeyError::Sign),
        }
        let ml_dsa_44 = SignatureLine {
            name: (&body.origin).into(),
            key_id: self.public.ml_dsa_44_id,
            signature,
        };

        text.push('\n');
        text.push_str(&ed25519.text());
        text.push_str(&ml_dsa_44.text());
        Ok(SignedCheckpoint(text))
    }
}

/// What the ML-DSA-44 key signs: the `CosignedSubtree` of C2SP's
/// [tlog-cosignature](https://c2sp.org/tlog-cosignature@v1.1.0), with the ledger as its own cosigner.
pub(super) fn cosigned_message(body: &Body, time: SigningTime) -> Vec<u8> {
    let name = body.origin.as_str().as_bytes();
    // An `Origin` has at most 255 bytes.
    let name_len = name.len() as u8;
    let mut message = b"subtree/v1\n\0".to_vec();
    message.push(name_len);
    message.extend_from_slice(name);
    message.extend_from_slice(&time.as_unix_seconds().to_be_bytes());
    message.push(name_len);
    message.extend_from_slice(name);
    message.extend_from_slice(&0_u64.to_be_bytes());
    message.extend_from_slice(&body.head.size().get().to_be_bytes());
    message.extend_from_slice(body.head.root().as_bytes());
    message
}

/// A pair of public keys, one of each kind, for the checkpoints of one ledger.
///
/// Whoever checks has to get them in a way that they trust, and not from the checkpoint's sender.
#[derive(Clone, PartialEq, Eq)]
pub struct PublicKeys {
    origin: Origin,
    ed25519: [u8; ED25519_KEY_LEN],
    ed25519_id: [u8; 4],
    ml_dsa_44: Box<[u8; ML_DSA_44_KEY_LEN]>,
    ml_dsa_44_id: [u8; 4],
}

impl fmt::Debug for PublicKeys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PublicKeys")
            .field("origin", &self.origin)
            .field("ed25519_id", &hex(self.ed25519_id))
            .field("ml_dsa_44_id", &hex(self.ml_dsa_44_id))
            .finish_non_exhaustive()
    }
}

/// Why two texts aren't a pair of public keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum InvalidPublicKeys {
    /// The first isn't the verifier key of an Ed25519 key.
    #[error("the first isn't a valid Ed25519 verifier key")]
    Ed25519,
    /// The second isn't the verifier key of an ML-DSA-44 key.
    #[error("the second isn't a valid ML-DSA-44 verifier key")]
    MlDsa44,
    /// They are for different ledgers.
    #[error("the two keys have different names")]
    DifferentNames,
}

impl PublicKeys {
    fn new(
        origin: Origin,
        ed25519: [u8; ED25519_KEY_LEN],
        ml_dsa_44: Box<[u8; ML_DSA_44_KEY_LEN]>,
    ) -> Self {
        Self {
            ed25519_id: key_id(&origin, ED25519_TYPE, &ed25519),
            ml_dsa_44_id: key_id(&origin, ML_DSA_44_TYPE, ml_dsa_44.as_slice()),
            origin,
            ed25519,
            ml_dsa_44,
        }
    }

    /// Reads the keys from two verifier keys, the text form of C2SP's
    /// [signed-note](https://c2sp.org/signed-note@v1.1.0#verifier-keys).
    pub fn from_verifier_keys(ed25519: &str, ml_dsa_44: &str) -> Result<Self, InvalidPublicKeys> {
        let (origin, ed25519) =
            parse_verifier_key(ed25519, ED25519_TYPE).ok_or(InvalidPublicKeys::Ed25519)?;
        let (other, ml_dsa_44) =
            parse_verifier_key(ml_dsa_44, ML_DSA_44_TYPE).ok_or(InvalidPublicKeys::MlDsa44)?;
        if origin != other {
            return Err(InvalidPublicKeys::DifferentNames);
        }
        Ok(Self::new(origin, *ed25519, ml_dsa_44))
    }

    /// The Ed25519 key as a verifier key.
    pub fn ed25519_verifier_key(&self) -> String {
        verifier_key(&self.origin, self.ed25519_id, ED25519_TYPE, &self.ed25519)
    }

    /// The ML-DSA-44 key as a verifier key.
    pub fn ml_dsa_44_verifier_key(&self) -> String {
        verifier_key(
            &self.origin,
            self.ml_dsa_44_id,
            ML_DSA_44_TYPE,
            self.ml_dsa_44.as_slice(),
        )
    }

    /// The name of the ledger that the keys are for.
    pub fn origin(&self) -> &Origin {
        &self.origin
    }

    pub(super) fn ed25519_id(&self) -> [u8; 4] {
        self.ed25519_id
    }

    pub(super) fn ml_dsa_44_id(&self) -> [u8; 4] {
        self.ml_dsa_44_id
    }

    pub(super) fn check_ed25519(&self, body: &Body, signature: &[u8]) -> Result<(), CheckError> {
        UnparsedPublicKey::new(&ED25519, &self.ed25519)
            .verify(body.text().as_bytes(), signature)
            .map_err(|_| CheckError::WrongSignature)
    }

    /// Checks the time and signature in an ML-DSA-44 line, and returns the time.
    pub(super) fn check_ml_dsa_44(
        &self,
        body: &Body,
        time_and_signature: &[u8],
    ) -> Result<SigningTime, CheckError> {
        let Some((time, signature)) = time_and_signature.split_first_chunk() else {
            return Err(CheckError::WrongSignature);
        };
        let time = SigningTime::from_unix_seconds(u64::from_be_bytes(*time))
            .map_err(|_| CheckError::WrongSignature)?;
        UnparsedPublicKey::new(&ML_DSA_44, self.ml_dsa_44.as_slice())
            .verify(&cosigned_message(body, time), signature)
            .map_err(|_| CheckError::WrongSignature)?;
        Ok(time)
    }
}

/// The first four bytes of a hash over the name, the type and the key. It tells keys apart, and proves
/// nothing.
fn key_id(name: &Origin, kind: u8, key: &[u8]) -> [u8; 4] {
    let mut hasher = Sha256::new();
    hasher.update(name.as_str());
    hasher.update([b'\n', kind]);
    hasher.update(key);
    let hash: [u8; 32] = hasher.finalize().into();
    let [a, b, c, d, ..] = hash;
    [a, b, c, d]
}

fn hex(id: [u8; 4]) -> String {
    format!("{:08x}", u32::from_be_bytes(id))
}

fn verifier_key(name: &Origin, id: [u8; 4], kind: u8, key: &[u8]) -> String {
    let mut bytes = vec![kind];
    bytes.extend_from_slice(key);
    format!("{name}+{}+{}", hex(id), Base64::encode_string(&bytes))
}

fn parse_verifier_key<const N: usize>(text: &str, kind: u8) -> Option<(Origin, Box<[u8; N]>)> {
    let (name, rest) = text.split_once('+')?;
    let (id, key) = rest.split_once('+')?;
    let name: Origin = name.parse().ok()?;
    let bytes = decode(key)?;
    let (&found, key) = bytes.split_first()?;
    let key: Box<[u8; N]> = key.to_vec().try_into().ok()?;
    (found == kind && id == hex(key_id(&name, kind, key.as_slice()))).then_some((name, key))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The example in C2SP's signed-note. Its text isn't a checkpoint.
    #[test]
    fn accepts_the_signature_in_the_specification() {
        let text = "example.com/foo+530d903a+AekyeRrm56hApGFkyQR4ZCbV54Id2LKaANYcrnKv3U2k";
        let (name, key) = parse_verifier_key::<ED25519_KEY_LEN>(text, ED25519_TYPE)
            .expect("the example is valid");
        let id = key_id(&name, ED25519_TYPE, key.as_slice());
        assert_eq!(verifier_key(&name, id, ED25519_TYPE, key.as_slice()), text);

        let line = SignatureLine::parse(
            "\u{2014} example.com/foo Uw2QOkn8srV1yJGh2VYRlL1Tnagv1YEq6TfXppzi2ONncAlTgK7Ztg1ERYNZXsYjOBH3mFXmRKuwHjG1Yu72IneyaQM=",
        )
        .expect("the example is valid");
        assert!(line.name == name);
        assert_eq!(line.key_id, id);
        let key = UnparsedPublicKey::new(&ED25519, key.as_slice());
        assert!(
            key.verify(b"This is an example message.\n", &line.signature)
                .is_ok()
        );
        assert!(
            key.verify(b"This is another message.\n", &line.signature)
                .is_err()
        );
    }
}
