use crate::db::DbState;
use crate::models::SearchResult;
use rusqlite::params;
use tauri::State;

#[tauri::command]
pub fn search_all(db_state: State<DbState>, query: String) -> Result<Vec<SearchResult>, String> {
    let conn = db_state.conn.lock().map_err(|e| e.to_string())?;

    let mut stmt = conn
        .prepare(
            "SELECT entity_type, entity_id, title, content, rank
             FROM search_index
             WHERE search_index MATCH ?
             ORDER BY rank
             LIMIT 100",
        )
        .map_err(|e| e.to_string())?;

    let results = stmt
        .query_map(params![&query], |row| {
            Ok(SearchResult {
                entity_type: row.get(0)?,
                entity_id: row.get(1)?,
                title: row.get(2)?,
                content: row.get(3)?,
                rank: row.get(4)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(results)
}
