use rusqlite::{Connection, Result as SqlResult};
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

pub struct DbState {
    pub conn: Mutex<Connection>,
}

pub fn init_database(app: &AppHandle) -> SqlResult<()> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .expect("Failed to get app data directory");

    // Ensure the directory exists
    std::fs::create_dir_all(&app_data_dir).expect("Failed to create app data directory");

    let db_path = app_data_dir.join("pm_project.db");
    println!("Database path: {}", db_path.display());

    let conn = Connection::open(&db_path)?;

    // Enable WAL mode for better concurrency and crash recovery
    conn.execute_batch("PRAGMA journal_mode=WAL;")?;

    // Run migrations
    run_migrations(&conn)?;

    // Store the connection in Tauri state
    app.manage(DbState {
        conn: Mutex::new(conn),
    });

    Ok(())
}

fn run_migrations(conn: &Connection) -> SqlResult<()> {
    // Create migrations table if it doesn't exist
    conn.execute(
        "CREATE TABLE IF NOT EXISTS _migrations (
            version INTEGER PRIMARY KEY,
            applied_at TEXT NOT NULL DEFAULT (datetime('now'))
        )",
        [],
    )?;

    // Check current version
    let current_version: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM _migrations",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);

    println!("Current database version: {}", current_version);

    // Apply migrations
    if current_version < 1 {
        println!("Applying migration 1: Initial schema");
        conn.execute_batch(include_str!("migrations/001_initial_schema.sql"))?;
        conn.execute("INSERT INTO _migrations (version) VALUES (1)", [])?;
    }

    println!("Database migrations complete");
    Ok(())
}

pub fn get_db_path(app: &AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .expect("Failed to get app data directory")
        .join("pm_project.db")
}
