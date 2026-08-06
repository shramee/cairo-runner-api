use anyhow::Context;
use cairo_lang_compiler::{
    db::RootDatabase, diagnostics::DiagnosticsReporter, project::ProjectError,
};
use cairo_lang_diagnostics::ToOption;
use cairo_lang_filesystem::{
    db::CrateConfiguration,
    ids::{CrateId, CrateInput, Directory, SmolStrId},
    set_crate_config,
};
use cairo_lang_formatter::cairo_formatter::FormattableInput;
use cairo_lang_runner::{SierraCasmRunner, StarknetState, casm_run::format_next_item};
use cairo_lang_sierra_generator::{
    db::SierraGenGroup,
    program_generator::SierraProgramWithDebug,
    replace_ids::{DebugReplacer, SierraIdReplacer},
};
use cairo_lang_starknet::{
    contract::{find_contracts, get_contracts_info},
    starknet_plugin_suite,
};
use salsa::Database;
use std::collections::BTreeMap;

const MEMORY_OUTPUT: bool = false;

pub fn setup_input_string_project(
    db: &mut dyn Database,
    input: String,
) -> Result<CrateInput, ProjectError> {
    let crate_id = CrateId::plain(db, SmolStrId::from(db, "lib"));
    let file_id = FormattableInput::to_file_id(&input, db).unwrap();

    let dir = Directory::Virtual {
        files: BTreeMap::from([("lib.cairo".into(), file_id)]),
        dirs: BTreeMap::new(),
    };

    set_crate_config!(
        db,
        crate_id,
        Some(CrateConfiguration::default_for_root(dir))
    );
    let crate_id = CrateId::plain(db, SmolStrId::from(db, "lib"));
    Ok(crate_id.long(db).clone().into_crate_input(db))
}

pub fn run_cairo_code(code: String) -> anyhow::Result<String> {
    let mut db_builder = RootDatabase::builder();
    db_builder.detect_corelib();
    db_builder.with_default_plugin_suite(starknet_plugin_suite());

    let db = &mut db_builder.build()?;
    run_cairo_code_in_db(db, code)
}

/// Runs Cairo code using an already configured database.
///
/// This is used by the WebAssembly runner, which supplies the same compiler
/// database with corelib registered as a virtual filesystem instead of reading
/// it from disk.
pub fn run_cairo_code_in_db(db: &mut RootDatabase, code: String) -> anyhow::Result<String> {
    let mut output = String::new();
    let main_crate_input = setup_input_string_project(db, code)?;

    let mut diagnostics = String::new();
    let mut reporter = DiagnosticsReporter::callback(|diagnostic| {
        diagnostics += format!("{}\n", diagnostic).as_str()
    })
    .with_crates(&[main_crate_input.clone()]);

    let compilation_failed = reporter.check(db);
    drop(reporter);
    if compilation_failed {
        let diagnostics = diagnostics.trim();
        if diagnostics.is_empty() {
            anyhow::bail!("Compilation failed without any diagnostics.");
        }
        anyhow::bail!(diagnostics.to_owned());
    }

    let main_crate_ids = CrateInput::into_crate_ids(db, [main_crate_input]);
    let main_crate_id = main_crate_ids[0];

    let SierraProgramWithDebug {
        program: sierra_program,
        debug_info: _,
    } = db
        .get_sierra_program([main_crate_id].into())
        .to_option()
        .with_context(|| "Compilation failed without any diagnostics.")?;

    let replacer = DebugReplacer { db };
    replacer.enrich_function_names(&mut sierra_program.clone());

    let contracts = find_contracts(db, &[main_crate_id]);
    let contracts_info = get_contracts_info(db, contracts, &replacer)?;
    let sierra_program = replacer.apply(&sierra_program);

    let runner = SierraCasmRunner::new(sierra_program.clone(), None, contracts_info, None)
        .with_context(|| "Failed to create Sierra runner.")?;

    let result = runner
        .run_function_with_starknet_context(
            runner.find_function("::main")?,
            vec![],
            None,
            StarknetState::default(),
        )
        .with_context(|| "Failed to run the function.")?;

    match result.value {
        cairo_lang_runner::RunResultValue::Success(values) => {
            output += format!("Run completed successfully, returning {values:?}\n").as_str();
        }
        cairo_lang_runner::RunResultValue::Panic(values) => {
            output += format!("Run panicked with [").as_str();
            let mut felts = values.into_iter();
            let mut first = true;
            while let Some(item) = format_next_item(&mut felts) {
                if !first {
                    output += format!(", ").as_str();
                }
                first = false;
                output += format!("{}", item.quote_if_string()).as_str();
            }
            output += format!("].\n").as_str();
        }
    }

    if MEMORY_OUTPUT {
        output += format!("Full memory: [").as_str();
        for cell in &result.memory {
            match cell {
                None => output += format!("_, ").as_str(),
                Some(value) => output += format!("{value}, ").as_str(),
            }
        }
        output += format!("]").as_str();
    }

    Ok(output)
}

#[cfg(test)]
mod runner_tests {
    use super::*;

    pub fn run_cairo_code_string_output(code: String) -> String {
        match run_cairo_code(code) {
            Ok(output) => output,
            Err(e) => format!("Error: {}", e),
        }
    }

    #[test]
    fn test_cairo_code_success1() {
        let code = r#"
fn main(){// this is some Cairo code
}"#;
        let output = run_cairo_code_string_output(code.to_string());
        assert!(output.contains("Run completed successfully, returning"));
    }

    #[test]
    fn test_cairo_code_success() {
        let code = r#"
            fn main() -> felt252 {
                return 42;
            }
        "#;
        let output = run_cairo_code_string_output(code.to_string());
        assert!(output.contains("Run completed successfully, returning"));
    }

    #[test]
    fn test_cairo_code_compile_error() {
        let code = r#"
            fn main() -> felt252 {
                4 + 5;
            }
        "#;
        let output = match run_cairo_code(code.to_string()) {
            Ok(_) => panic!("output should have error"),
            Err(e) => format!("{}", e),
        };
        assert!(output.contains("Unexpected return type."));
    }

    #[test]
    fn test_cairo_code_parser_error_has_diagnostics() {
        let code = "fn main() {} }";
        let error = run_cairo_code(code.to_string()).unwrap_err().to_string();

        assert!(!error.trim().is_empty());
        assert!(error.contains("error["), "unexpected error: {error}");
        assert!(error.contains(code), "unexpected error: {error}");
    }

    #[test]
    fn test_cairo_code_panic() {
        let code = r#"
            fn main() {
                panic!("good_error_has_occurred");
            }
        "#;
        let output = run_cairo_code_string_output(code.to_string());
        assert!(output.contains("Run panicked with"));
        assert!(output.contains("good_error_has_occurred"));
    }
}
