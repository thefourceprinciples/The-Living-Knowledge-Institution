//! CUCFS v2.1 integration library.
//!
//! The modules in this crate are newly authored integration implementations
//! unless their file-level documentation explicitly identifies recovered
//! layout material. Historical recovery candidates remain under recovery/.

pub mod btree;
pub mod compression;
pub mod extract;
pub mod fsck;
pub mod ingest;
pub mod layout;
pub mod mkfs;
pub mod policy;
