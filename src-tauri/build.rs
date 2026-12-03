fn main() {
    // `generate_context!` needs the frontend folder to exist at compile time. CI and a
    // fresh clone have not run `pnpm build` yet, so make sure the folder is there.
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
    let dist = std::path::Path::new(&manifest_dir).join("../dist");
    std::fs::create_dir_all(dist).expect("create the frontend output folder");
    tauri_build::build()
}
