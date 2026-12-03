//! The Tauri configuration names the application and the shell is wired to a window.

use std::fs;
use std::path::Path;

fn config() -> serde_json::Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tauri.conf.json");
    let text = fs::read_to_string(path).expect("src-tauri/tauri.conf.json must exist");
    serde_json::from_str(&text).expect("tauri.conf.json must be valid JSON")
}

/// The directive that governs scripts: `script-src` when present, otherwise `default-src`.
fn effective_script_src(csp: &str) -> &str {
    let directives: Vec<&str> = csp.split(';').map(str::trim).collect();
    let find = |name: &str| {
        directives
            .iter()
            .copied()
            .find(|d| d.split_whitespace().next() == Some(name))
    };
    find("script-src")
        .or_else(|| find("default-src"))
        .expect("the CSP must define script-src or default-src")
}

#[test]
fn tauri_config_names_the_application() {
    let config = config();
    assert_eq!(config["productName"], "Research Evaluation Assistant");
    assert_eq!(config["identifier"], "com.gamug.research-evaluator");
}

#[test]
fn tauri_config_defines_the_main_window() {
    let config = config();
    let windows = config["app"]["windows"]
        .as_array()
        .expect("app.windows must be a list");
    assert_eq!(windows.len(), 1);
    assert_eq!(windows[0]["title"], "Research Evaluation Assistant");
}

#[test]
fn placeholder_folders_moved_under_src() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    for module in ["commands", "parser", "config"] {
        assert!(
            src.join(module).is_dir(),
            "src-tauri/src/{module} must exist"
        );
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for module in ["commands", "parser", "config"] {
        assert!(
            !root.join(module).exists(),
            "src-tauri/{module} must be moved"
        );
    }
}

#[test]
fn tauri_config_restricts_the_content_security_policy() {
    let config = config();
    let csp = config["app"]["security"]["csp"]
        .as_str()
        .expect("app.security.csp must be a restrictive policy, not null");
    assert!(csp.contains("default-src 'self'"));
    let scripts = effective_script_src(csp);
    assert!(
        !scripts.contains("'unsafe-inline'") && !scripts.contains("'unsafe-eval'"),
        "the production CSP must not allow inline or eval scripts, got: {scripts}"
    );
}

#[test]
fn effective_script_src_ignores_inline_styles() {
    let csp = "default-src 'self'; style-src 'self' 'unsafe-inline'";
    assert_eq!(effective_script_src(csp), "default-src 'self'");
}

#[test]
fn effective_script_src_prefers_the_script_directive() {
    let csp = "default-src 'self' 'unsafe-inline'; script-src 'self'";
    assert_eq!(effective_script_src(csp), "script-src 'self'");
}

#[test]
fn effective_script_src_falls_back_to_default_src() {
    let csp = "img-src 'self'; default-src 'self' 'unsafe-inline'";
    assert!(effective_script_src(csp).contains("'unsafe-inline'"));
}

#[test]
fn tauri_config_serves_the_vite_build() {
    let config = config();
    assert_eq!(config["build"]["frontendDist"], "../dist");
    assert_eq!(config["build"]["devUrl"], "http://localhost:1420");
    assert_eq!(config["build"]["beforeBuildCommand"], "pnpm build");
}
