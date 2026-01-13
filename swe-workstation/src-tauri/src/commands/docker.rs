// Docker管理命令
use crate::models::{CommandResult, DockerContainer, DockerImage};
use crate::services::AppState;
use tauri::{Emitter, State, Window};
use tokio::sync::mpsc;

/// 检查Docker状态
#[tauri::command]
pub async fn check_docker_status(state: State<'_, AppState>) -> Result<bool, String> {
    state
        .docker_service
        .check_status()
        .await
        .map_err(|e| e.to_string())
}

/// 列出镜像
#[tauri::command]
pub async fn list_images(state: State<'_, AppState>) -> Result<Vec<DockerImage>, String> {
    state
        .docker_service
        .list_images()
        .await
        .map_err(|e| e.to_string())
}

/// 删除镜像
#[tauri::command]
pub async fn remove_image(
    state: State<'_, AppState>,
    image_id: String,
    force: bool,
) -> Result<(), String> {
    state
        .docker_service
        .remove_image(&image_id, force)
        .await
        .map_err(|e| e.to_string())
}

/// 构建镜像
#[tauri::command]
pub async fn build_image(
    state: State<'_, AppState>,
    window: Window,
    dockerfile_path: String,
    tag: String,
) -> Result<String, String> {
    let (tx, mut rx) = mpsc::channel::<String>(100);

    // 在后台处理进度消息
    let window_clone = window.clone();
    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            let _ = window_clone.emit("docker-build-progress", &msg);
        }
    });

    let dockerfile_path = std::path::PathBuf::from(&dockerfile_path);

    state
        .docker_service
        .build_image(&dockerfile_path, &tag, tx)
        .await
        .map_err(|e| e.to_string())
}

/// 列出容器
#[tauri::command]
pub async fn list_containers(
    state: State<'_, AppState>,
    all: bool,
) -> Result<Vec<DockerContainer>, String> {
    state
        .docker_service
        .list_containers(all)
        .await
        .map_err(|e| e.to_string())
}

/// 创建容器
#[tauri::command]
pub async fn create_container(
    state: State<'_, AppState>,
    name: String,
    image: String,
    working_dir: Option<String>,
) -> Result<String, String> {
    state
        .docker_service
        .create_container(&name, &image, working_dir.as_deref())
        .await
        .map_err(|e| e.to_string())
}

/// 启动容器
#[tauri::command]
pub async fn start_container(
    state: State<'_, AppState>,
    container_id: String,
) -> Result<(), String> {
    state
        .docker_service
        .start_container(&container_id)
        .await
        .map_err(|e| e.to_string())
}

/// 停止容器
#[tauri::command]
pub async fn stop_container(
    state: State<'_, AppState>,
    container_id: String,
) -> Result<(), String> {
    state
        .docker_service
        .stop_container(&container_id)
        .await
        .map_err(|e| e.to_string())
}

/// 删除容器
#[tauri::command]
pub async fn remove_container(
    state: State<'_, AppState>,
    container_id: String,
    force: bool,
) -> Result<(), String> {
    state
        .docker_service
        .remove_container(&container_id, force)
        .await
        .map_err(|e| e.to_string())
}

/// 获取容器日志
#[tauri::command]
pub async fn get_container_logs(
    state: State<'_, AppState>,
    container_id: String,
    tail: Option<usize>,
) -> Result<String, String> {
    state
        .docker_service
        .get_logs(&container_id, tail)
        .await
        .map_err(|e| e.to_string())
}

/// 在容器中执行命令
#[tauri::command]
pub async fn exec_in_container(
    state: State<'_, AppState>,
    container_id: String,
    command: Vec<String>,
) -> Result<CommandResult, String> {
    let cmd: Vec<&str> = command.iter().map(|s| s.as_str()).collect();

    state
        .docker_service
        .exec_command(&container_id, cmd)
        .await
        .map_err(|e| e.to_string())
}
