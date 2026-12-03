fn main() {
    // `generate_context!` needs the frontend folder to exist at compile time. CI and a
    // fresh clone have not run `pnpm build` yet, so make sure the folder is there.
    std::fs::create_dir_all("../dist").expect("create the frontend output folder");
    tauri_build::build()
}
