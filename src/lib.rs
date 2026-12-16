//! Create New Age — the one `impl Hooks` at the crate root.
//!
//! Slice 1 ships the standalone copper wire family as registries content plus
//! the pure crafting rules in [`runtime`]. No hooks are needed for
//! place/readback/crafting: wiring and energy transfer are
//! `blocked(parent-surface: create_reborn:electrical_connector)` until the
//! parent Create port (`create_reborn`) lands that surface.
use mod_api::{self, Hooks};

pub mod runtime;

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {}
