// 任务包管理命令
use crate::models::{Task, TaskMetadata};
use crate::services::AppState;
use std::path::PathBuf;
use tauri::State;

/// 列出所有任务
#[tauri::command]
pub async fn list_tasks(state: State<'_, AppState>) -> Result<Vec<Task>, String> {
    let mut manager = state.task_manager.write().await;
    manager.scan_tasks().map_err(|e| e.to_string())
}

/// 导入任务包
#[tauri::command]
pub async fn import_task(
    state: State<'_, AppState>,
    source_path: String,
) -> Result<Task, String> {
    let source_path = PathBuf::from(&source_path);
    let mut manager = state.task_manager.write().await;
    manager.import_task(&source_path).map_err(|e| e.to_string())
}

/// 获取任务详情
#[tauri::command]
pub async fn get_task_detail(
    state: State<'_, AppState>,
    task_id: String,
) -> Result<Task, String> {
    let manager = state.task_manager.read().await;
    manager
        .get_task(&task_id)
        .cloned()
        .ok_or_else(|| "任务不存在".to_string())
}

/// 更新任务元数据
#[tauri::command]
pub async fn update_task_metadata(
    state: State<'_, AppState>,
    task_id: String,
    metadata: TaskMetadata,
) -> Result<(), String> {
    let mut manager = state.task_manager.write().await;
    manager
        .update_metadata(&task_id, metadata)
        .map_err(|e| e.to_string())
}

/// 删除任务
#[tauri::command]
pub async fn delete_task(
    state: State<'_, AppState>,
    task_id: String,
) -> Result<(), String> {
    let mut manager = state.task_manager.write().await;
    manager.delete_task(&task_id).map_err(|e| e.to_string())
}

/// 导出任务包
#[tauri::command]
pub async fn export_task(
    state: State<'_, AppState>,
    task_id: String,
    output_path: String,
    format: String,
) -> Result<String, String> {
    let manager = state.task_manager.read().await;
    let task = manager
        .get_task(&task_id)
        .ok_or_else(|| "任务不存在".to_string())?;

    let source_dir = PathBuf::from(&task.path);
    let output_path = PathBuf::from(&output_path);

    let archive_format = match format.to_lowercase().as_str() {
        "zip" => crate::models::ArchiveFormat::Zip,
        "tar.gz" | "tgz" => crate::models::ArchiveFormat::TarGz,
        "tar" => crate::models::ArchiveFormat::Tar,
        "7z" => crate::models::ArchiveFormat::SevenZ,
        _ => return Err("不支持的压缩格式".to_string()),
    };

    state
        .archive_service
        .create(&source_dir, &output_path, archive_format)
        .map(|p| p.to_string_lossy().to_string())
        .map_err(|e| e.to_string())
}
