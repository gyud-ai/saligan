//! Checkpoints: signed summaries of a ledger, in the format of C2SP's
//! [tlog-checkpoint](https://c2sp.org/tlog-checkpoint@v1.1.0).
//!
//! A checkpoint has the ledger's name, its number of entries and its root hash. The server signs it
//! twice, with Ed25519 and with ML-DSA-44. C2SP asks a reader for one valid signature, and this module
//! always asks for both.
//!
//! ```
//! use saligan::checkpoint::{Origin, SecretKeys, SigningTime, UncheckedCheckpoint};
//! use saligan::tree::{Fingerprint, Tree};
//!
//! let mut tree = Tree::new();
//! tree.push(&Fingerprint::from_bytes([1; 32]))?;
//!
//! // The server signs.
//! let keys = SecretKeys::generate("example.org/parcels".parse::<Origin>()?)?;
//! let signed = keys.sign(tree.head(), SigningTime::from_unix_seconds(1_800_000_000)?)?;
//!
//! // Someone else reads it, and knows the public keys from elsewhere.
//! let trusted = [keys.public_keys().clone()];
//! let checked = UncheckedCheckpoint::parse(signed.as_str().as_bytes())?.check(&trusted)?;
//! assert_eq!(checked.head(), tree.head());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! What was only read, and not checked, can't be used:
//!
//! ```compile_fail,E0599
//! use saligan::checkpoint::UncheckedCheckpoint;
//!
//! let checkpoint = UncheckedCheckpoint::parse(b"")?;
//! let _ = checkpoint.head();
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::fmt;
use std::str::FromStr;

use base64ct::{Base64, Encoding};
use thiserror::Error;

use crate::tree::{RootHash, TreeHead, TreeSize};

pub use keys::{InvalidPublicKeys, KeyError, PublicKeys, SecretKeys};

mod keys;
#[cfg(test)]
mod tests;

/// The most signatures that a checkpoint may have. C2SP says that a reader must accept at least 16.
pub const MAX_SIGNATURES: usize = 32;

/// How each signature line starts: an em dash and a space.
const SIGNATURE_START: &str = "\u{2014} ";

/// The name that a ledger has in its checkpoints, which C2SP calls the log's origin.
///
/// This checks C2SP's rules for such a name. It doesn't check the four parts that the design proposes
/// for the name of a ledger.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Origin(String);

/// A name that C2SP doesn't allow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum InvalidOrigin {
    /// It has no characters.
    #[error("the name is empty")]
    Empty,
    /// It has more than 255 bytes.
    #[error("the name has {0} bytes, and 255 is the most")]
    TooLong(usize),
    /// It has a space, a plus sign or a control character.
    #[error("the name has a character that isn't allowed: {0:?}")]
    Forbidden(char),
}

impl Origin {
    /// The name as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for Origin {
    type Err = InvalidOrigin;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        if name.is_empty() {
            return Err(InvalidOrigin::Empty);
        }
        if name.len() > usize::from(u8::MAX) {
            return Err(InvalidOrigin::TooLong(name.len()));
        }
        match forbidden_character(name) {
            Some(c) => Err(InvalidOrigin::Forbidden(c)),
            None => Ok(Self(name.to_owned())),
        }
    }
}

impl fmt::Display for Origin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Finds a character that C2SP doesn't allow in a name.
fn forbidden_character(name: &str) -> Option<char> {
    name.chars()
        .find(|&c| c == '+' || c.is_whitespace() || c < ' ')
}

/// When the server says that it signed, in whole seconds since the start of 1970 in UTC.
///
/// It comes from the server's own clock, so it isn't proof of when that was.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SigningTime(u64);

/// A time that a checkpoint can't have: 0, which C2SP uses for signatures without a time, or more than
/// 2^63 − 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[error("a checkpoint can't be signed at the time {0}")]
pub struct InvalidSigningTime(u64);

impl SigningTime {
    /// Checks a time.
    pub fn from_unix_seconds(seconds: u64) -> Result<Self, InvalidSigningTime> {
        if seconds == 0 || i64::try_from(seconds).is_err() {
            return Err(InvalidSigningTime(seconds));
        }
        Ok(Self(seconds))
    }

    /// The time in seconds.
    pub fn as_unix_seconds(self) -> u64 {
        self.0
    }
}

/// The three lines that are signed.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Body {
    origin: Origin,
    head: TreeHead,
}

impl Body {
    /// The lines, each with its newline.
    fn text(&self) -> String {
        let root = Base64::encode_string(self.head.root().as_bytes());
        format!("{}\n{}\n{root}\n", self.origin, self.head.size().get())
    }

    fn parse(text: &str) -> Result<Self, ParseError> {
        let mut lines = text.split_terminator('\n');
        let (Some(origin), Some(size), Some(root)) = (lines.next(), lines.next(), lines.next())
        else {
            return Err(ParseError::MissingLine);
        };
        if lines.next().is_some() {
            return Err(ParseError::ExtensionLine);
        }
        let origin = origin.parse()?;
        let size = parse_size(size).ok_or(ParseError::Size)?;
        let root = decode(root)
            .and_then(|root| root.try_into().ok())
            .ok_or(ParseError::RootHash)?;
        let head =
            TreeHead::new(size, RootHash::from_bytes(root)).map_err(|_| ParseError::RootHash)?;
        Ok(Self { origin, head })
    }
}

/// Reads a number that is written in the one way that C2SP allows: digits only, without extra zeros.
fn parse_size(text: &str) -> Option<TreeSize> {
    let size: u64 = text.parse().ok()?;
    // `parse` also takes a plus sign and zeros in front.
    (size.to_string() == text).then(|| TreeSize::new(size).ok())?
}

/// Decodes base64, and refuses any spelling but the standard one.
fn decode(text: &str) -> Option<Vec<u8>> {
    Base64::decode_vec(text).ok()
}

/// A checkpoint that [`SecretKeys::sign`] made, ready to be sent or saved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignedCheckpoint(String);

impl SignedCheckpoint {
    /// The whole checkpoint as text, with its signatures.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The name in a signature line. It can be anyone's, and C2SP sets no limit on its length, unlike that
/// of an [`Origin`].
#[derive(Clone, Debug, PartialEq, Eq)]
struct KeyName(String);

impl KeyName {
    fn parse(name: &str) -> Option<Self> {
        (!name.is_empty() && forbidden_character(name).is_none()).then(|| Self(name.to_owned()))
    }
}

impl From<&Origin> for KeyName {
    fn from(origin: &Origin) -> Self {
        Self(origin.0.clone())
    }
}

impl PartialEq<Origin> for KeyName {
    fn eq(&self, origin: &Origin) -> bool {
        self.0 == origin.0
    }
}

/// One signature line.
#[derive(Clone, Debug, PartialEq, Eq)]
struct SignatureLine {
    name: KeyName,
    key_id: [u8; 4],
    signature: Vec<u8>,
}

impl SignatureLine {
    fn text(&self) -> String {
        let mut bytes = self.key_id.to_vec();
        bytes.extend_from_slice(&self.signature);
        format!(
            "{SIGNATURE_START}{} {}\n",
            self.name.0,
            Base64::encode_string(&bytes)
        )
    }

    fn parse(line: &str) -> Option<Self> {
        let (name, signature) = line.strip_prefix(SIGNATURE_START)?.split_once(' ')?;
        let bytes = decode(signature)?;
        let (key_id, signature) = bytes.split_first_chunk()?;
        if signature.is_empty() {
            return None;
        }
        Some(Self {
            name: KeyName::parse(name)?,
            key_id: *key_id,
            signature: signature.to_vec(),
        })
    }
}

/// A checkpoint that was read, and whose signatures nobody has checked yet. It shows nothing of what it
/// says, because that means nothing until [`UncheckedCheckpoint::check`] has passed.
#[derive(Clone)]
pub struct UncheckedCheckpoint {
    body: Body,
    signatures: Vec<SignatureLine>,
}

impl fmt::Debug for UncheckedCheckpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UncheckedCheckpoint")
            .finish_non_exhaustive()
    }
}

/// Why something isn't a checkpoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum ParseError {
    /// It isn't UTF-8 text.
    #[error("it isn't UTF-8 text")]
    NotText,
    /// It has a control character other than a newline.
    #[error("it has a control character")]
    ControlCharacter,
    /// It has no empty line with signatures after it, or its last line has no newline.
    #[error("it doesn't end in signature lines")]
    NoSignatures,
    /// It has fewer than three lines before the signatures.
    #[error("a line is missing")]
    MissingLine,
    /// It has more than three lines before the signatures. An ML-DSA-44 signature doesn't cover those.
    #[error("it has an extension line")]
    ExtensionLine,
    /// The ledger's name isn't allowed.
    #[error("the ledger's name isn't valid")]
    Origin(#[from] InvalidOrigin),
    /// The number of entries isn't a valid number, or isn't written in the standard way.
    #[error("the number of entries isn't valid")]
    Size,
    /// The root hash isn't 32 bytes in standard base64, or can't belong to a ledger without entries.
    #[error("the root hash isn't valid")]
    RootHash,
    /// It has more than [`MAX_SIGNATURES`] signatures.
    #[error("it has more than {MAX_SIGNATURES} signatures")]
    TooManySignatures,
    /// A signature line doesn't have the right form.
    #[error("a signature line isn't valid")]
    SignatureLine,
    /// Two signature lines have the same name and key ID.
    #[error("two signatures have the same name and key ID")]
    RepeatedKey,
}

/// Why a checkpoint can't be trusted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum CheckError {
    /// A signature that names a trusted key wasn't made by it, or not for this checkpoint.
    #[error("a signature from a trusted key is wrong")]
    WrongSignature,
    /// No trusted pair of keys made both an Ed25519 and an ML-DSA-44 signature.
    #[error("it doesn't have both signatures of a trusted pair of keys")]
    MissingSignature,
}

impl UncheckedCheckpoint {
    /// Reads a checkpoint.
    pub fn parse(bytes: &[u8]) -> Result<Self, ParseError> {
        let text = std::str::from_utf8(bytes).map_err(|_| ParseError::NotText)?;
        if text.bytes().any(|byte| byte < b' ' && byte != b'\n') {
            return Err(ParseError::ControlCharacter);
        }
        // The last empty line comes before the signatures.
        let Some(end) = text.rfind("\n\n") else {
            return Err(ParseError::NoSignatures);
        };
        let (body, lines) = (&text[..=end], &text[end + 2..]);
        let Some(lines) = lines.strip_suffix('\n') else {
            return Err(ParseError::NoSignatures);
        };

        let mut signatures: Vec<SignatureLine> = Vec::new();
        for line in lines.split('\n') {
            if signatures.len() == MAX_SIGNATURES {
                return Err(ParseError::TooManySignatures);
            }
            let Some(new) = SignatureLine::parse(line) else {
                return Err(ParseError::SignatureLine);
            };
            if signatures
                .iter()
                .any(|old| old.name == new.name && old.key_id == new.key_id)
            {
                return Err(ParseError::RepeatedKey);
            }
            signatures.push(new);
        }
        Ok(Self {
            body: Body::parse(body)?,
            signatures,
        })
    }

    /// Checks the signatures against the pairs of keys that the reader trusts for this ledger.
    ///
    /// It passes if one of the pairs made both an Ed25519 and an ML-DSA-44 signature. One signature
    /// from each of two pairs isn't enough. Signatures from other keys are ignored, but any wrong one
    /// from a trusted key is a refusal. Keys for a ledger with another name are never used.
    pub fn check(&self, trusted: &[PublicKeys]) -> Result<CheckedCheckpoint, CheckError> {
        let mut passed = None;
        for keys in trusted
            .iter()
            .filter(|keys| *keys.origin() == self.body.origin)
        {
            let mut by_ed25519 = false;
            let mut by_ml_dsa_44 = None;
            for line in self
                .signatures
                .iter()
                .filter(|line| line.name == self.body.origin)
            {
                if line.key_id == keys.ed25519_id() {
                    keys.check_ed25519(&self.body, &line.signature)?;
                    by_ed25519 = true;
                }
                if line.key_id == keys.ml_dsa_44_id() {
                    by_ml_dsa_44 = Some(keys.check_ml_dsa_44(&self.body, &line.signature)?);
                }
            }
            // The other pairs are still checked after this, because a wrong signature is a refusal.
            if let (None, true, Some(signed_at)) = (&passed, by_ed25519, by_ml_dsa_44) {
                passed = Some(CheckedCheckpoint {
                    body: self.body.clone(),
                    signed_at,
                });
            }
        }
        passed.ok_or(CheckError::MissingSignature)
    }
}

/// A checkpoint that has both signatures of a trusted pair of keys. Only
/// [`UncheckedCheckpoint::check`] makes one.
///
/// It shows that whoever has the keys signed this. It doesn't show that witnesses saw it, or that the
/// ledger only grew since an earlier checkpoint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckedCheckpoint {
    body: Body,
    signed_at: SigningTime,
}

impl CheckedCheckpoint {
    /// The ledger's name.
    pub fn origin(&self) -> &Origin {
        &self.body.origin
    }

    /// The ledger's size and root hash.
    pub fn head(&self) -> TreeHead {
        self.body.head
    }

    /// The time in the ML-DSA-44 signature, by the server's own clock. If several trusted pairs signed,
    /// it is from the first of them in the list that was given.
    pub fn signed_at(&self) -> SigningTime {
        self.signed_at
    }
}
