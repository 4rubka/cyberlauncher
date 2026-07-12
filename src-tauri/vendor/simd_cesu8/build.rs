//! Patched for CyberLauncher: always use the stable (non-SIMD) implementation.
//! The upstream build script auto-enabled a nightly-only SIMD path that no
//! longer compiles on current nightly (removed `array_chunks`/`error_in_core`).
fn main() {}
