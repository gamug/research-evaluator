//! The older `evaluations` table stays in the database after the persistence setting was removed
//! (adr-021): an upgraded database still has it, empty, and keeps its settings. Evaluations are
//! now stored as revisions; see `project_revisions.rs`.

use research_evaluator_lib::config::store::Store;

#[test]
fn an_older_database_gains_the_evaluations_table_and_keeps_its_settings() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.db");
    let old = Store::open_with_migrations(
        &path,
        &[(
            1,
            "CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY NOT NULL, value TEXT NOT NULL);",
        )],
    )
    .unwrap();
    old.set("consent_accepted", "true").unwrap();
    drop(old);
    let upgraded = Store::open(&path).unwrap();
    assert_eq!(
        upgraded.get("consent_accepted").unwrap().as_deref(),
        Some("true")
    );
    assert_eq!(upgraded.evaluation_count(), Ok(0));
}
