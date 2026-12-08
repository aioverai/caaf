//! Language-neutral CaaF execution primitives.
pub mod runtime;

#[cfg(target_arch = "wasm32")]
mod wasm;
