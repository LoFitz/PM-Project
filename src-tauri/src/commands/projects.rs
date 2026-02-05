use crate::db::DbState;
use crate::models::{CreateProjectInput, Project, ProjectStatus, UpdateProjectInput};
use rusqlite::{params, OptionalExtension};
use tauri::State;

#[tauri::command]
pub fn get_projects(db_state: State<DbState>) -> Result<Vec<Project>, String> {
    let conn = db_state.conn.lock().map_err(|e| e.to_string())?;

    let mut stmt = conn
        .prepare(
            "SELECT id, title, description, status, priority, start_date, due_date,
                    completed_date, color, icon, created_at, updated_at
             FROM projects
             WHERE deleted_at IS NULL
             ORDER BY created_at DESC",
        )
        .map_err(|e| e.to_string())?;

    let projects = stmt
        .query_map([], |row| {
            let status_str: String = row.get(3)?;
            let status = match status_str.as_str() {
                "active" => ProjectStatus::Active,
                "on_hold" => ProjectStatus::OnHold,
                "completed" => ProjectStatus::Completed,
                "archived" => ProjectStatus::Archived,
                _ => ProjectStatus::Active,
            };

            Ok(Project {
                id: row.get(0)?,
                title: row.get(1)?,
                description: row.get(2)?,
                status,
                priority: row.get(4)?,
                start_date: row.get(5)?,
                due_date: row.get(6)?,
                completed_date: row.get(7)?,
                color: row.get(8)?,
                icon: row.get(9)?,
                created_at: row.get(10)?,
                updated_at: row.get(11)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(projects)
}

#[tauri::command]
pub fn get_project(db_state: State<DbState>, id: String) -> Result<Option<Project>, String> {
    let conn = db_state.conn.lock().map_err(|e| e.to_string())?;

    let mut stmt = conn
        .prepare(
            "SELECT id, title, description, status, priority, start_date, due_date,
                    completed_date, color, icon, created_at, updated_at
             FROM projects
             WHERE id = ? AND deleted_at IS NULL",
        )
        .map_err(|e| e.to_string())?;

    let result = stmt
        .query_row(params![&id], |row| {
            let status_str: String = row.get(3)?;
            let status = match status_str.as_str() {
                "active" => ProjectStatus::Active,
                "on_hold" => ProjectStatus::OnHold,
                "completed" => ProjectStatus::Completed,
                "archived" => ProjectStatus::Archived,
                _ => ProjectStatus::Active,
            };

            Ok(Project {
                id: row.get(0)?,
                title: row.get(1)?,
                description: row.get(2)?,
                status,
                priority: row.get(4)?,
                start_date: row.get(5)?,
                due_date: row.get(6)?,
                completed_date: row.get(7)?,
                color: row.get(8)?,
                icon: row.get(9)?,
                created_at: row.get(10)?,
                updated_at: row.get(11)?,
            })
        })
        .optional()
        .map_err(|e| e.to_string())?;

    Ok(result)
}

#[tauri::command]
pub fn create_project(
    db_state: State<DbState>,
    input: CreateProjectInput,
) -> Result<Project, String> {
    let conn = db_state.conn.lock().map_err(|e| e.to_string())?;

    let id = uuid::Uuid::new_v4().to_string();
    let status = input
        .status
        .unwrap_or(ProjectStatus::Active);
    let priority = input.priority.unwrap_or(0);
    let status_str = format!("{:?}", status).to_lowercase();

    conn.execute(
        "INSERT INTO projects (id, title, description, status, priority, start_date,
                              due_date, color, icon)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            &id,
            &input.title,
            &input.description,
            &status_str,
            priority,
            &input.start_date,
            &input.due_date,
            &input.color,
            &input.icon,
        ],
    )
    .map_err(|e| e.to_string())?;

    drop(conn);

    // Fetch and return the created project
    get_project(db_state, id)?
        .ok_or_else(|| "Failed to create project".to_string())
}

#[tauri::command]
pub fn update_project(
    db_state: State<DbState>,
    id: String,
    input: UpdateProjectInput,
) -> Result<Project, String> {
    let conn = db_state.conn.lock().map_err(|e| e.to_string())?;

    let mut updates = Vec::new();
    let mut params_vec: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    if let Some(title) = &input.title {
        updates.push("title = ?");
        params_vec.push(Box::new(title.clone()));
    }
    if let Some(description) = &input.description {
        updates.push("description = ?");
        params_vec.push(Box::new(description.clone()));
    }
    if let Some(status) = &input.status {
        updates.push("status = ?");
        let status_str = format!("{:?}", status).to_lowercase();
        params_vec.push(Box::new(status_str));
    }
    if let Some(priority) = input.priority {
        updates.push("priority = ?");
        params_vec.push(Box::new(priority));
    }
    if let Some(start_date) = &input.start_date {
        updates.push("start_date = ?");
        params_vec.push(Box::new(start_date.clone()));
    }
    if let Some(due_date) = &input.due_date {
        updates.push("due_date = ?");
        params_vec.push(Box::new(due_date.clone()));
    }
    if let Some(completed_date) = &input.completed_date {
        updates.push("completed_date = ?");
        params_vec.push(Box::new(completed_date.clone()));
    }
    if let Some(color) = &input.color {
        updates.push("color = ?");
        params_vec.push(Box::new(color.clone()));
    }
    if let Some(icon) = &input.icon {
        updates.push("icon = ?");
        params_vec.push(Box::new(icon.clone()));
    }

    if updates.is_empty() {
        return Err("No fields to update".to_string());
    }

    let query = format!("UPDATE projects SET {} WHERE id = ?", updates.join(", "));
    params_vec.push(Box::new(id.clone()));

    let params_refs: Vec<&dyn rusqlite::ToSql> =
        params_vec.iter().map(|p| p.as_ref()).collect();

    conn.execute(&query, params_refs.as_slice())
        .map_err(|e| e.to_string())?;

    drop(conn);

    // Fetch and return the updated project
    get_project(db_state, id)?
        .ok_or_else(|| "Project not found".to_string())
}

#[tauri::command]
pub fn delete_project(db_state: State<DbState>, id: String) -> Result<(), String> {
    let conn = db_state.conn.lock().map_err(|e| e.to_string())?;

    // Soft delete
    conn.execute(
        "UPDATE projects SET deleted_at = datetime('now') WHERE id = ?",
        params![&id],
    )
    .map_err(|e| e.to_string())?;

    Ok(())
}
