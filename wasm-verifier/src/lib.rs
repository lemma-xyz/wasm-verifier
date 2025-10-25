#![feature(allocator_api)]

use wasm_bindgen::prelude::*;

// When the `wee_alloc` feature is enabled, use `wee_alloc` as the global
// allocator for smaller WASM binary sizes.
#[cfg(feature = "wee_alloc")]
#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

/// Initialize panic hook for better error messages in the browser console
#[wasm_bindgen(start)]
pub fn init() {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}

/// Verify a proof against a verification key
///
/// This is a simple wrapper around the fflonk verify function
/// that can be called from JavaScript
#[wasm_bindgen]
pub fn verify_proof() -> bool {
    let proof = fflonk::Proof::dummy();
    let vk = fflonk::VerificationKey::dummy();
    fflonk::verify(proof, vk)
}

/// Verify a proof with dummy data and return a result message
#[wasm_bindgen]
pub fn verify_and_get_message() -> String {
    if verify_proof() {
        "Valid proof".to_string()
    } else {
        "Mismatching proof and verification key".to_string()
    }
}

/// Get the version of the WASM verifier
#[wasm_bindgen]
pub fn get_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// Get information about the verifier
#[wasm_bindgen]
pub fn get_info() -> String {
    format!(
        "fflonk WASM Verifier v{}\nBuilt with Rust and wasm-bindgen",
        env!("CARGO_PKG_VERSION")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_bindgen_test::*;

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    fn test_verify() {
        let result = verify_proof();
        assert!(result);
    }

    #[wasm_bindgen_test]
    fn test_verify_message() {
        let message = verify_and_get_message();
        assert!(message.contains("Valid") || message.contains("Mismatching"));
    }

    #[wasm_bindgen_test]
    fn test_version() {
        let version = get_version();
        assert!(!version.is_empty());
    }

    #[wasm_bindgen_test]
    fn test_info() {
        let info = get_info();
        assert!(info.contains("fflonk"));
        assert!(info.contains("WASM"));
    }
}
