fn main() {
    // `include_dir!` embeds the directory without a generated per-file source
    // list. Watching the directory makes additions/removals trigger a rebuild.
    println!("cargo:rerun-if-changed=../corelib");
}
