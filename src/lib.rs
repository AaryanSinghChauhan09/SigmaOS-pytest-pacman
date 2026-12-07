//! SigmaOS pytest-pacman component.
//!
//! Rust implementation of `archlinux/pytest-pacman`: a fixture library that
//! generates pacman localdb and syncdb trees from package specifications —
//! for testing pacman/alpm tooling without a real system.
//!
//! Upstream is a pytest plugin (`pytest_pacman/plugin.py`) that writes
//! `desc`/`files`/`pkginfo` files and sync `.db` tar archives from JSON
//! package dicts. This port provides the same generation as a library.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod error;
pub mod fixture;
pub mod pkg;

pub use error::PytestPacmanError;
pub use fixture::{PacmanFixture, SyncDbSpec};
pub use pkg::{render_desc, render_files, render_pkginfo, TestPackage};
