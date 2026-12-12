//! Finds what the trainer's game actions need in the title's image: the places of its cheat system by short byte
//! patterns ([`sites`]) and its script natives by the shape of their handlers ([`natives`]). Platform-free: the
//! DLL reads the mapped image and hands the bytes here.
//!
//! From ProjectLeonida/mandy 17d47959 (GPL-3.0-or-later): `sites` is d3d12/crates/leonida-loader/src/game_actions.rs,
//! `natives` is d3d12/crates/leonida-loader/src/natives.rs and `pattern` the `Pattern` of vipatch.rs, each modified
//! as its header says. `pe` is new.

pub mod engine;
pub mod natives;
pub mod pattern;
pub mod pe;
pub mod sites;
