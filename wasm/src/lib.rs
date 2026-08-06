//! Cairo runner compiled to WebAssembly.
//!
//! The exported `run(code)` and `test(code)` functions mirror the API crate's
//! `/run` and `/test` endpoints. Corelib is embedded as a virtual filesystem,
//! so the generated module never needs host filesystem access.

use std::panic;

use cairo_runner_types::CairoRunResponse;
use wasm_bindgen::prelude::*;

use crate::runner::{run_cairo_code, run_cairo_tests};

pub mod corelib;
pub mod runner;

/// Runs a Cairo program's `main` and returns a JSON `CairoRunResponse`.
#[wasm_bindgen(js_name = run)]
pub fn run_js(code: &str) -> String {
    serialize_response(process(code, false))
}

/// Runs Cairo `#[test]` functions and returns a JSON `CairoRunResponse`.
#[wasm_bindgen(js_name = test)]
pub fn test_js(code: &str) -> String {
    serialize_response(process(code, true))
}

fn serialize_response(response: CairoRunResponse) -> String {
    serde_json::to_string(&response).expect("response serialization cannot fail")
}

fn process(code: &str, is_test: bool) -> CairoRunResponse {
    let result = panic::catch_unwind(|| {
        if is_test {
            run_cairo_tests(code.to_owned()).map(|summary| summary.notes().to_string())
        } else {
            run_cairo_code(code.to_owned())
        }
    });

    match result {
        Ok(Ok(message)) => CairoRunResponse {
            message,
            success: true,
        },
        Ok(Err(message)) => CairoRunResponse {
            message: message.to_string(),
            success: false,
        },
        Err(panic_info) => {
            let message = if let Some(message) = panic_info.downcast_ref::<&str>() {
                (*message).to_string()
            } else if let Some(message) = panic_info.downcast_ref::<String>() {
                message.clone()
            } else {
                "Cairo runner panicked".to_string()
            };
            CairoRunResponse {
                message: format!("Panic occurred: {message}"),
                success: false,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_code() {
        let response = process("", false);
        assert!(
            response
                .message
                .contains("Function with suffix `::main` to run not found."),
            "unexpected message: {}",
            response.message
        );
        assert!(!response.success);
    }

    #[test]
    fn runs_main() {
        let response = process("fn main() -> felt252 {0x25}", false);
        assert!(
            response
                .message
                .contains("Run completed successfully, returning")
        );
        assert!(response.success);
    }

    #[test]
    fn runs_nested_corelib_module() {
        let code = r#"
            use core::num::traits::Pow;
            fn main() -> u8 { 2_u8.pow(3_usize) }
        "#;
        let response = process(code, false);
        assert!(response.success, "unexpected message: {}", response.message);
        assert!(response.message.contains('8'));
    }

    #[test]
    fn runs_zero_tests_for_main_only_source() {
        let response = process("fn main() -> felt252 {0x25}", true);
        assert_eq!(response.message, "running 0 tests");
        assert!(response.success);
    }

    #[test]
    fn runs_cairo_tests() {
        let code = r#"
            #[test]
            fn test_pass() {assert(true, 'should pass');}
            #[test]
            fn test_fail() {assert(false, 'should fail');}
        "#;
        let response = process(code, true);
        assert!(response.message.contains("running 2 tests"));
        assert!(response.message.contains("test lib::test_pass ... ok"));
        assert!(response.message.contains("test lib::test_fail ... fail"));
        assert!(response.success);
    }

    #[test]
    fn serializes_the_shared_api_response_shape() {
        let json = run_js("fn main() -> felt252 {0x25}");
        let response: CairoRunResponse = serde_json::from_str(&json).unwrap();
        assert!(response.success);
        assert!(!response.message.is_empty());
    }
}
