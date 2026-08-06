//! Cairo execution backed by an embedded virtual corelib.
//!
//! Compilation and execution live in `cairo-runners`, exactly as they do for
//! the HTTP API. This module only supplies the filesystem-free database setup
//! required by `wasm32-unknown-unknown`.

use cairo_lang_compiler::db::RootDatabase;
use cairo_lang_filesystem::cfg::{Cfg, CfgSet};
use cairo_lang_starknet::starknet_plugin_suite;
use cairo_lang_test_plugin::test_plugin_suite;
use cairo_runners::{
    main_runner::run_cairo_code_in_db,
    test_runner::{TestsSummary, run_cairo_tests_in_db},
};

use crate::corelib::init_embedded_corelib;

fn build_db(cfg: Option<CfgSet>) -> anyhow::Result<RootDatabase> {
    let mut builder = RootDatabase::builder();
    let is_test = cfg.is_some();
    if let Some(cfg) = cfg {
        builder.with_cfg(cfg);
    }
    if is_test {
        builder.with_default_plugin_suite(test_plugin_suite());
    }
    builder.with_default_plugin_suite(starknet_plugin_suite());
    let mut db = builder.build()?;
    init_embedded_corelib(&mut db);
    Ok(db)
}

/// Runs a Cairo program's `main` using the same implementation as `/run`.
pub fn run_cairo_code(code: String) -> anyhow::Result<String> {
    let mut db = build_db(None)?;
    run_cairo_code_in_db(&mut db, code)
}

/// Runs Cairo `#[test]` functions using the same implementation as `/test`.
pub fn run_cairo_tests(code: String) -> anyhow::Result<TestsSummary> {
    let cfg = CfgSet::from_iter([Cfg::name("test"), Cfg::kv("target", "test")]);
    let mut db = build_db(Some(cfg))?;
    run_cairo_tests_in_db(&mut db, code)
}
