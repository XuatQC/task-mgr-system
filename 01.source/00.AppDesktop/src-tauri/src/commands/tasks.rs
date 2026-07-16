use sqlx::SqlitePool;
use tauri::State;

use crate::error::AppResult;
use crate::models::{NewTodo, Project, Task, TaskFilter};
use crate::repository::{projects, tasks};

#[tauri::command]
pub async fn list_tasks_cmd(
    filter: TaskFilter,
    pool: State<'_, SqlitePool>,
) -> AppResult<Vec<Task>> {
    tasks::list_tasks(&pool, filter).await
}

#[tauri::command]
pub async fn create_todo_cmd(todo: NewTodo, pool: State<'_, SqlitePool>) -> AppResult<i64> {
    tasks::create_todo(&pool, todo).await
}

#[tauri::command]
pub async fn set_task_status_cmd(
    id: i64,
    status: String,
    pool: State<'_, SqlitePool>,
) -> AppResult<()> {
    tasks::set_status(&pool, id, &status).await
}

#[tauri::command]
pub async fn delete_todo_cmd(id: i64, pool: State<'_, SqlitePool>) -> AppResult<()> {
    tasks::delete_todo(&pool, id).await
}

#[tauri::command]
pub async fn list_projects_cmd(pool: State<'_, SqlitePool>) -> AppResult<Vec<Project>> {
    projects::list_projects(&pool).await
}
