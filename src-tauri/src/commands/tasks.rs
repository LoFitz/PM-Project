use crate::db::DbState;
use crate::models::{CreateTaskInput, Task, TaskStatus, UpdateTaskInput};
use rusqlite::{params, OptionalExtension};
use tauri::State;

#[tauri::command]
pub fn get_tasks(db_state: State<DbState>, project_id: String) -> Result<Vec<Task>, String> {
    let conn = db_state.conn.lock().map_err(|e| e.to_string())?;

    let mut stmt = conn
        .prepare(
            "SELECT id, project_id, parent_task_id, title, description, status, priority,
                    due_date, start_date, completed_date, estimated_minutes, position,
                    is_milestone, created_at, updated_at
             FROM tasks
             WHERE project_id = ? AND deleted_at IS NULL
             ORDER BY position ASC, created_at ASC",
        )
        .map_err(|e| e.to_string())?;

    let tasks = stmt
        .query_map(params![&project_id], |row| {
            let status_str: String = row.get(5)?;
            let status = match status_str.as_str() {
                "todo" => TaskStatus::Todo,
                "in_progress" => TaskStatus::InProgress,
                "blocked" => TaskStatus::Blocked,
                "completed" => TaskStatus::Completed,
                "cancelled" => TaskStatus::Cancelled,
                _ => TaskStatus::Todo,
            };

            Ok(Task {
                id: row.get(0)?,
                project_id: row.get(1)?,
                parent_task_id: row.get(2)?,
                title: row.get(3)?,
                description: row.get(4)?,
                status,
                priority: row.get(6)?,
                due_date: row.get(7)?,
                start_date: row.get(8)?,
                completed_date: row.get(9)?,
                estimated_minutes: row.get(10)?,
                position: row.get(11)?,
                is_milestone: row.get(12)?,
                created_at: row.get(13)?,
                updated_at: row.get(14)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(tasks)
}

#[tauri::command]
pub fn get_task(db_state: State<DbState>, id: String) -> Result<Option<Task>, String> {
    let conn = db_state.conn.lock().map_err(|e| e.to_string())?;

    let mut stmt = conn
        .prepare(
            "SELECT id, project_id, parent_task_id, title, description, status, priority,
                    due_date, start_date, completed_date, estimated_minutes, position,
                    is_milestone, created_at, updated_at
             FROM tasks
             WHERE id = ? AND deleted_at IS NULL",
        )
        .map_err(|e| e.to_string())?;

    let result = stmt
        .query_row(params![&id], |row| {
            let status_str: String = row.get(5)?;
            let status = match status_str.as_str() {
                "todo" => TaskStatus::Todo,
                "in_progress" => TaskStatus::InProgress,
                "blocked" => TaskStatus::Blocked,
                "completed" => TaskStatus::Completed,
                "cancelled" => TaskStatus::Cancelled,
                _ => TaskStatus::Todo,
            };

            Ok(Task {
                id: row.get(0)?,
                project_id: row.get(1)?,
                parent_task_id: row.get(2)?,
                title: row.get(3)?,
                description: row.get(4)?,
                status,
                priority: row.get(6)?,
                due_date: row.get(7)?,
                start_date: row.get(8)?,
                completed_date: row.get(9)?,
                estimated_minutes: row.get(10)?,
                position: row.get(11)?,
                is_milestone: row.get(12)?,
                created_at: row.get(13)?,
                updated_at: row.get(14)?,
            })
        })
        .optional()
        .map_err(|e| e.to_string())?;

    Ok(result)
}

#[tauri::command]
pub fn create_task(db_state: State<DbState>, input: CreateTaskInput) -> Result<Task, String> {
    let conn = db_state.conn.lock().map_err(|e| e.to_string())?;

    let id = uuid::Uuid::new_v4().to_string();
    let status = input.status.unwrap_or(TaskStatus::Todo);
    let priority = input.priority.unwrap_or(0);
    let is_milestone = input.is_milestone.unwrap_or(false);
    let status_str = format!("{:?}", status).to_lowercase();

    // Get the next position for this project
    let max_position: Option<f64> = conn
        .query_row(
            "SELECT MAX(position) as max_pos FROM tasks WHERE project_id = ? AND deleted_at IS NULL",
            params![&input.project_id],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())?
        .flatten();

    let position = max_position.unwrap_or(0.0) + 1.0;

    conn.execute(
        "INSERT INTO tasks (id, project_id, parent_task_id, title, description, status,
                           priority, due_date, start_date, estimated_minutes, position,
                           is_milestone)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            &id,
            &input.project_id,
            &input.parent_task_id,
            &input.title,
            &input.description,
            &status_str,
            priority,
            &input.due_date,
            &input.start_date,
            &input.estimated_minutes,
            position,
            is_milestone,
        ],
    )
    .map_err(|e| e.to_string())?;

    drop(conn);

    // Fetch and return the created task
    get_task(db_state, id)?
        .ok_or_else(|| "Failed to create task".to_string())
}

#[tauri::command]
pub fn update_task(
    db_state: State<DbState>,
    id: String,
    input: UpdateTaskInput,
) -> Result<Task, String> {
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
    if let Some(due_date) = &input.due_date {
        updates.push("due_date = ?");
        params_vec.push(Box::new(due_date.clone()));
    }
    if let Some(start_date) = &input.start_date {
        updates.push("start_date = ?");
        params_vec.push(Box::new(start_date.clone()));
    }
    if let Some(completed_date) = &input.completed_date {
        updates.push("completed_date = ?");
        params_vec.push(Box::new(completed_date.clone()));
    }
    if let Some(estimated_minutes) = input.estimated_minutes {
        updates.push("estimated_minutes = ?");
        params_vec.push(Box::new(estimated_minutes));
    }
    if let Some(position) = input.position {
        updates.push("position = ?");
        params_vec.push(Box::new(position));
    }
    if let Some(is_milestone) = input.is_milestone {
        updates.push("is_milestone = ?");
        params_vec.push(Box::new(is_milestone));
    }

    if updates.is_empty() {
        return Err("No fields to update".to_string());
    }

    let query = format!("UPDATE tasks SET {} WHERE id = ?", updates.join(", "));
    params_vec.push(Box::new(id.clone()));

    let params_refs: Vec<&dyn rusqlite::ToSql> =
        params_vec.iter().map(|p| p.as_ref()).collect();

    conn.execute(&query, params_refs.as_slice())
        .map_err(|e| e.to_string())?;

    drop(conn);

    // Fetch and return the updated task
    get_task(db_state, id)?
        .ok_or_else(|| "Task not found".to_string())
}

#[tauri::command]
pub fn delete_task(db_state: State<DbState>, id: String) -> Result<(), String> {
    let conn = db_state.conn.lock().map_err(|e| e.to_string())?;

    // Soft delete
    conn.execute(
        "UPDATE tasks SET deleted_at = datetime('now') WHERE id = ?",
        params![&id],
    )
    .map_err(|e| e.to_string())?;

    Ok(())
}
