// 测试执行命令
use crate::models::TaskStatus;
use crate::services::AppState;
use std::collections::HashMap;
use std::sync::Arc;
use tauri::{Emitter, State, Window};
use tokio::sync::RwLock;

// 存储正在运行的测试
lazy_static::lazy_static! {
    static ref RUNNING_TESTS: Arc<RwLock<HashMap<String, bool>>> =
        Arc::new(RwLock::new(HashMap::new()));
}

/// 生成任务对应的镜像标签
fn get_image_tag(task_id: &str) -> String {
    format!("swe-test-{}", task_id.to_lowercase().replace("__", "-"))
}

/// 检查任务的镜像是否存在
#[tauri::command]
pub async fn check_task_image(
    state: State<'_, AppState>,
    task_id: String,
) -> Result<bool, String> {
    let image_tag = get_image_tag(&task_id);
    let images = state
        .docker_service
        .list_images()
        .await
        .map_err(|e| e.to_string())?;

    Ok(images.iter().any(|img| img.tags.contains(&image_tag)))
}

/// 仅构建镜像（异步，立即返回）
#[tauri::command]
pub async fn build_task_image(
    state: State<'_, AppState>,
    window: Window,
    task_id: String,
) -> Result<(), String> {
    // 检查是否已在运行
    {
        let tests = RUNNING_TESTS.read().await;
        if tests.get(&task_id).copied().unwrap_or(false) {
            return Err("任务正在处理中".to_string());
        }
    }

    // 标记为运行中
    {
        let mut tests = RUNNING_TESTS.write().await;
        tests.insert(task_id.clone(), true);
    }

    // 获取任务信息
    let task = {
        let manager = state.task_manager.read().await;
        manager
            .get_task(&task_id)
            .cloned()
            .ok_or_else(|| "任务不存在".to_string())?
    };

    // 检查 Dockerfile 是否存在
    let dockerfile_path = std::path::PathBuf::from(&task.path).join("Dockerfile");
    if !dockerfile_path.exists() {
        {
            let mut tests = RUNNING_TESTS.write().await;
            tests.remove(&task_id);
        }
        return Err("Dockerfile不存在".to_string());
    }

    // 更新状态为构建中
    {
        let mut manager = state.task_manager.write().await;
        let _ = manager.update_status(&task_id, TaskStatus::Building);
    }

    let _ = window.emit("test-status", serde_json::json!({
        "task_id": task_id,
        "status": "building",
        "message": "开始构建Docker镜像..."
    }));

    // 获取需要的数据
    let docker_service = state.docker_service.clone();
    let task_manager = state.task_manager.clone();
    let image_tag = get_image_tag(&task_id);

    // 在后台线程中执行构建
    tokio::spawn(async move {
        let (tx, mut rx) = tokio::sync::mpsc::channel::<String>(100);

        // 转发构建日志
        let window_clone = window.clone();
        let task_id_clone = task_id.clone();
        tokio::spawn(async move {
            while let Some(msg) = rx.recv().await {
                let _ = window_clone.emit("test-log", serde_json::json!({
                    "task_id": task_id_clone,
                    "log": msg
                }));
            }
        });

        let build_result = docker_service
            .build_image(&dockerfile_path, &image_tag, tx)
            .await;

        // 清理运行标记
        {
            let mut tests = RUNNING_TESTS.write().await;
            tests.remove(&task_id);
        }

        match build_result {
            Ok(_) => {
                // 构建成功，更新状态为 ImageBuilt
                {
                    let mut manager = task_manager.write().await;
                    let _ = manager.update_status(&task_id, TaskStatus::ImageBuilt);
                }
                let _ = window.emit("test-status", serde_json::json!({
                    "task_id": task_id,
                    "status": "image_built",
                    "message": "镜像构建完成"
                }));
            }
            Err(e) => {
                {
                    let mut manager = task_manager.write().await;
                    let _ = manager.update_status(&task_id, TaskStatus::Failed);
                }
                let _ = window.emit("test-status", serde_json::json!({
                    "task_id": task_id,
                    "status": "failed",
                    "message": format!("构建失败: {}", e)
                }));
            }
        }
    });

    // 立即返回，构建在后台进行
    Ok(())
}

/// 仅运行测试（需要镜像已存在，异步，立即返回）
#[tauri::command]
pub async fn run_test_only(
    state: State<'_, AppState>,
    window: Window,
    task_id: String,
) -> Result<(), String> {
    // 检查镜像是否存在
    let image_tag = get_image_tag(&task_id);
    let images = state
        .docker_service
        .list_images()
        .await
        .map_err(|e| e.to_string())?;

    if !images.iter().any(|img| img.tags.contains(&image_tag)) {
        return Err("镜像不存在，请先构建镜像".to_string());
    }

    // 检查是否已在运行
    {
        let tests = RUNNING_TESTS.read().await;
        if tests.get(&task_id).copied().unwrap_or(false) {
            return Err("测试已在运行中".to_string());
        }
    }

    // 标记为运行中
    {
        let mut tests = RUNNING_TESTS.write().await;
        tests.insert(task_id.clone(), true);
    }

    // 更新状态为测试中
    {
        let mut manager = state.task_manager.write().await;
        let _ = manager.update_status(&task_id, TaskStatus::Testing);
    }

    let _ = window.emit("test-status", serde_json::json!({
        "task_id": task_id,
        "status": "testing",
        "message": "开始运行测试..."
    }));

    // 获取需要的数据
    let docker_service = state.docker_service.clone();
    let task_manager = state.task_manager.clone();

    // 在后台线程中执行测试
    tokio::spawn(async move {
        // 创建并启动容器运行测试
        let container_name = format!("swe-test-{}-{}", task_id.to_lowercase().replace("__", "-"), chrono::Utc::now().timestamp());

        match docker_service.create_container(&container_name, &image_tag, Some("/testbed")).await {
            Ok(container_id) => {
                // 启动容器
                if let Err(e) = docker_service.start_container(&container_id).await {
                    let _ = window.emit("test-log", serde_json::json!({
                        "task_id": task_id,
                        "log": format!("启动容器失败: {}", e)
                    }));
                }

                // 执行验证脚本
                let result = docker_service
                    .exec_command(&container_id, vec!["python", "/root/run_verification.py"])
                    .await;

                match result {
                    Ok(cmd_result) => {
                        let _ = window.emit("test-log", serde_json::json!({
                            "task_id": task_id,
                            "log": cmd_result.stdout
                        }));

                        if !cmd_result.stderr.is_empty() {
                            let _ = window.emit("test-log", serde_json::json!({
                                "task_id": task_id,
                                "log": format!("STDERR: {}", cmd_result.stderr)
                            }));
                        }

                        let status = if cmd_result.success {
                            TaskStatus::Completed
                        } else {
                            TaskStatus::Failed
                        };

                        {
                            let mut manager = task_manager.write().await;
                            let _ = manager.update_status(&task_id, status.clone());
                        }

                        let _ = window.emit("test-status", serde_json::json!({
                            "task_id": task_id,
                            "status": if cmd_result.success { "completed" } else { "failed" },
                            "message": if cmd_result.success { "测试完成" } else { "测试失败" }
                        }));
                    }
                    Err(e) => {
                        {
                            let mut manager = task_manager.write().await;
                            let _ = manager.update_status(&task_id, TaskStatus::Failed);
                        }
                        let _ = window.emit("test-status", serde_json::json!({
                            "task_id": task_id,
                            "status": "failed",
                            "message": format!("执行测试失败: {}", e)
                        }));
                    }
                }

                // 清理容器
                let _ = docker_service.stop_container(&container_id).await;
                let _ = docker_service.remove_container(&container_id, true).await;
            }
            Err(e) => {
                {
                    let mut manager = task_manager.write().await;
                    let _ = manager.update_status(&task_id, TaskStatus::Failed);
                }
                let _ = window.emit("test-status", serde_json::json!({
                    "task_id": task_id,
                    "status": "failed",
                    "message": format!("创建容器失败: {}", e)
                }));
            }
        }

        // 清理运行标记
        {
            let mut tests = RUNNING_TESTS.write().await;
            tests.remove(&task_id);
        }
    });

    // 立即返回，测试在后台进行
    Ok(())
}

/// 运行验证测试（异步，立即返回）
#[tauri::command]
pub async fn run_verification(
    state: State<'_, AppState>,
    window: Window,
    task_id: String,
) -> Result<(), String> {
    // 检查是否已在运行
    {
        let tests = RUNNING_TESTS.read().await;
        if tests.get(&task_id).copied().unwrap_or(false) {
            return Err("测试已在运行中".to_string());
        }
    }

    // 标记为运行中
    {
        let mut tests = RUNNING_TESTS.write().await;
        tests.insert(task_id.clone(), true);
    }

    // 获取任务信息
    let task = {
        let manager = state.task_manager.read().await;
        manager
            .get_task(&task_id)
            .cloned()
            .ok_or_else(|| "任务不存在".to_string())?
    };

    // 检查 Dockerfile 是否存在
    let dockerfile_path = std::path::PathBuf::from(&task.path).join("Dockerfile");
    if !dockerfile_path.exists() {
        {
            let mut tests = RUNNING_TESTS.write().await;
            tests.remove(&task_id);
        }
        let _ = window.emit("test-status", serde_json::json!({
            "task_id": task_id,
            "status": "failed",
            "message": "Dockerfile不存在"
        }));
        return Err("Dockerfile不存在".to_string());
    }

    // 更新状态为构建中
    {
        let mut manager = state.task_manager.write().await;
        let _ = manager.update_status(&task_id, TaskStatus::Building);
    }

    let _ = window.emit("test-status", serde_json::json!({
        "task_id": task_id,
        "status": "building",
        "message": "开始构建Docker镜像..."
    }));

    // 获取需要的数据
    let docker_service = state.docker_service.clone();
    let task_manager = state.task_manager.clone();
    let image_tag = format!("swe-test-{}", task_id.to_lowercase().replace("__", "-"));

    // 在后台线程中执行完整流程
    tokio::spawn(async move {
        let (tx, mut rx) = tokio::sync::mpsc::channel::<String>(100);

        // 转发构建日志
        let window_clone = window.clone();
        let task_id_clone = task_id.clone();
        tokio::spawn(async move {
            while let Some(msg) = rx.recv().await {
                let _ = window_clone.emit("test-log", serde_json::json!({
                    "task_id": task_id_clone,
                    "log": msg
                }));
            }
        });

        let build_result = docker_service
            .build_image(&dockerfile_path, &image_tag, tx)
            .await;

        if let Err(e) = build_result {
            // 构建失败
            {
                let mut tests = RUNNING_TESTS.write().await;
                tests.remove(&task_id);
            }
            {
                let mut manager = task_manager.write().await;
                let _ = manager.update_status(&task_id, TaskStatus::Failed);
            }
            let _ = window.emit("test-status", serde_json::json!({
                "task_id": task_id,
                "status": "failed",
                "message": format!("构建失败: {}", e)
            }));
            return;
        }

        // 更新状态为测试中
        {
            let mut manager = task_manager.write().await;
            let _ = manager.update_status(&task_id, TaskStatus::Testing);
        }

        let _ = window.emit("test-status", serde_json::json!({
            "task_id": task_id,
            "status": "testing",
            "message": "镜像构建完成，开始运行测试..."
        }));

        // 创建并启动容器运行测试
        let container_name = format!("swe-test-{}-{}", task_id.to_lowercase().replace("__", "-"), chrono::Utc::now().timestamp());

        match docker_service.create_container(&container_name, &image_tag, Some("/testbed")).await {
            Ok(container_id) => {
                // 启动容器
                if let Err(e) = docker_service.start_container(&container_id).await {
                    let _ = window.emit("test-log", serde_json::json!({
                        "task_id": task_id,
                        "log": format!("启动容器失败: {}", e)
                    }));
                }

                // 执行验证脚本
                let result = docker_service
                    .exec_command(&container_id, vec!["python", "/root/run_verification.py"])
                    .await;

                match result {
                    Ok(cmd_result) => {
                        let _ = window.emit("test-log", serde_json::json!({
                            "task_id": task_id,
                            "log": cmd_result.stdout
                        }));

                        if !cmd_result.stderr.is_empty() {
                            let _ = window.emit("test-log", serde_json::json!({
                                "task_id": task_id,
                                "log": format!("STDERR: {}", cmd_result.stderr)
                            }));
                        }

                        let status = if cmd_result.success {
                            TaskStatus::Completed
                        } else {
                            TaskStatus::Failed
                        };

                        {
                            let mut manager = task_manager.write().await;
                            let _ = manager.update_status(&task_id, status.clone());
                        }

                        let _ = window.emit("test-status", serde_json::json!({
                            "task_id": task_id,
                            "status": if cmd_result.success { "completed" } else { "failed" },
                            "message": if cmd_result.success { "测试完成" } else { "测试失败" }
                        }));
                    }
                    Err(e) => {
                        {
                            let mut manager = task_manager.write().await;
                            let _ = manager.update_status(&task_id, TaskStatus::Failed);
                        }
                        let _ = window.emit("test-status", serde_json::json!({
                            "task_id": task_id,
                            "status": "failed",
                            "message": format!("执行测试失败: {}", e)
                        }));
                    }
                }

                // 清理容器
                let _ = docker_service.stop_container(&container_id).await;
                let _ = docker_service.remove_container(&container_id, true).await;
            }
            Err(e) => {
                {
                    let mut manager = task_manager.write().await;
                    let _ = manager.update_status(&task_id, TaskStatus::Failed);
                }
                let _ = window.emit("test-status", serde_json::json!({
                    "task_id": task_id,
                    "status": "failed",
                    "message": format!("创建容器失败: {}", e)
                }));
            }
        }

        // 清理运行标记
        {
            let mut tests = RUNNING_TESTS.write().await;
            tests.remove(&task_id);
        }
    });

    // 立即返回，完整流程在后台进行
    Ok(())
}

/// 获取测试状态
#[tauri::command]
pub async fn get_test_status(task_id: String) -> Result<bool, String> {
    let tests = RUNNING_TESTS.read().await;
    Ok(tests.get(&task_id).copied().unwrap_or(false))
}

/// 停止测试
#[tauri::command]
pub async fn stop_test(task_id: String) -> Result<(), String> {
    let mut tests = RUNNING_TESTS.write().await;
    tests.remove(&task_id);
    // 实际上需要停止对应的容器，这里简化处理
    Ok(())
}
