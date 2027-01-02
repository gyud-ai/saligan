//! Saligan is an audit ledger that aims to be tamper-evident: a later change to its records shows to
//! anyone who holds an earlier signed summary.
//!
//! It is experimental. So far it has only the [hash tree](tree) and [checkpoints](checkpoint), and no ledger to
//! use them with. Don't rely on it for real data.

pub mod checkpoint;
pub mod tree;
