use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use cairo_lang_filesystem::db::{
    CORELIB_VERSION, CrateConfiguration, CrateSettings, Edition, ExperimentalFeaturesConfig,
    set_crate_configs_input, update_crate_configuration_input_helper,
};
use cairo_lang_filesystem::ids::{
    CrateLongId, DirectoryInput, FileInput, FileKind, VirtualFileInput,
};
use cairo_lang_utils::Intern;
use include_dir::{Dir, include_dir};
use salsa::Database;
use semver::Version;

/// The complete corelib checkout is embedded directly into the wasm binary.
///
/// Keeping this as a directory embed means a Cairo upgrade can replace the
/// `corelib/` tree without updating a generated Rust file list.
static CORELIB: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/../corelib");

/// Registers the embedded `corelib/src` tree as the virtual `core` crate.
pub fn init_embedded_corelib(db: &mut dyn Database) {
    let core = CrateLongId::core(db).intern(db);
    let source = CORELIB
        .get_dir("src")
        .expect("the embedded corelib must contain src/");

    let config = CrateConfiguration {
        root: build_tree(source).into_directory(db),
        settings: CrateSettings {
            name: None,
            edition: Edition::V2025_12,
            version: Version::parse(CORELIB_VERSION).ok(),
            cfg_set: Default::default(),
            dependencies: Default::default(),
            experimental_features: ExperimentalFeaturesConfig {
                negative_impls: true,
                associated_item_constraints: true,
                coupons: true,
                user_defined_inline_macros: true,
                repr_ptrs: true,
            },
        },
        cache_file: None,
    };

    let crate_configs = update_crate_configuration_input_helper(db, core, Some(config));
    set_crate_configs_input(db, Some(crate_configs));
}

/// Recursively translates an embedded directory to Cairo's virtual filesystem.
fn build_tree(dir: &Dir<'_>) -> DirectoryInput {
    let files = dir
        .files()
        .filter(|file| file.path().extension().is_some_and(|ext| ext == "cairo"))
        .map(|file| {
            let name = file_name(file.path());
            let content = file
                .contents_utf8()
                .unwrap_or_else(|| panic!("corelib file is not UTF-8: {}", file.path().display()));
            (
                name.clone(),
                FileInput::Virtual(VirtualFileInput {
                    parent: None,
                    name,
                    content: Arc::from(content),
                    code_mappings: Arc::from([]),
                    kind: FileKind::Module,
                    original_item_removed: false,
                }),
            )
        })
        .collect::<BTreeMap<_, _>>();

    let dirs = dir
        .dirs()
        .map(|child| (file_name(child.path()), Box::new(build_tree(child))))
        .collect::<BTreeMap<_, _>>();

    DirectoryInput::Virtual { files, dirs }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .expect("embedded paths always have a file name")
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embeds_the_complete_corelib_directory() {
        assert!(CORELIB.contains("Scarb.toml"));
        assert!(CORELIB.contains("cairo_project.toml"));
        assert!(CORELIB.contains("src/lib.cairo"));
        assert!(CORELIB.contains("src/starknet/storage/map.cairo"));
        assert!(CORELIB.contains("src/num/traits/ops/pow.cairo"));
    }

    #[test]
    fn builds_nested_virtual_directories() {
        let DirectoryInput::Virtual { dirs, .. } = build_tree(CORELIB.get_dir("src").unwrap())
        else {
            panic!("corelib root should be virtual");
        };
        assert!(dirs.contains_key("starknet"));
        assert!(dirs.contains_key("num"));
    }
}
