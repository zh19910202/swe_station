// GitHub 相关命令
use crate::services::{AppState, PrIssueValidation};
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;
use tauri::{Emitter, State, Window};
use tokio::sync::RwLock;
use tokio::time::timeout;

/// 正在进行的验证任务 ID 集合
lazy_static::lazy_static! {
    static ref VALIDATING_TASKS: Arc<RwLock<HashSet<String>>> = Arc::new(RwLock::new(HashSet::new()));
}

/// 验证超时时间（秒）
const VALIDATION_TIMEOUT_SECS: u64 = 30;

/// 设置 GitHub Token
#[tauri::command]
pub async fn set_github_token(
    state: State<'_, AppState>,
    token: String,
) -> Result<(), String> {
    let mut github_service = state.github_service.write().await;
    github_service.set_token(token);
    Ok(())
}

/// 验证 PR 和 Issue 的关联性
#[tauri::command]
pub async fn validate_pr_issue(
    state: State<'_, AppState>,
    window: Window,
    task_id: String,
) -> Result<PrIssueValidation, String> {
    // 检查是否已有该任务的验证在进行中
    {
        let validating = VALIDATING_TASKS.read().await;
        if validating.contains(&task_id) {
            return Err("该任务已有验证正在进行中".to_string());
        }
    }

    // 标记为正在验证
    {
        let mut validating = VALIDATING_TASKS.write().await;
        validating.insert(task_id.clone());
    }

    // 获取任务信息
    let task = {
        let manager = state.task_manager.read().await;
        manager
            .get_task(&task_id)
            .cloned()
            .ok_or_else(|| "任务不存在".to_string())?
    };

    // 获取元数据中的 pr_url 和 issue_url
    let metadata = task
        .metadata
        .ok_or_else(|| {
            // 清理验证状态
            let task_id_clone = task_id.clone();
            tokio::spawn(async move {
                let mut validating = VALIDATING_TASKS.write().await;
                validating.remove(&task_id_clone);
            });
            "任务元数据不存在".to_string()
        })?;

    let pr_url = metadata
        .extra
        .get("pr_url")
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            let task_id_clone = task_id.clone();
            tokio::spawn(async move {
                let mut validating = VALIDATING_TASKS.write().await;
                validating.remove(&task_id_clone);
            });
            "pr_url 不存在".to_string()
        })?
        .to_string();

    let issue_url = metadata
        .extra
        .get("issue_url")
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            let task_id_clone = task_id.clone();
            tokio::spawn(async move {
                let mut validating = VALIDATING_TASKS.write().await;
                validating.remove(&task_id_clone);
            });
            "issue_url 不存在".to_string()
        })?
        .to_string();

    // 发送验证开始事件
    let _ = window.emit("pr-issue-validation-start", serde_json::json!({
        "task_id": task_id,
        "pr_url": pr_url,
        "issue_url": issue_url,
    }));

    // 执行验证（带超时）
    let github_service = state.github_service.clone();
    let task_id_for_validation = task_id.clone();
    let task_id_for_check = task_id.clone();

    let validation_future = async move {
        // 检查是否已被取消
        {
            let validating = VALIDATING_TASKS.read().await;
            if !validating.contains(&task_id_for_check) {
                return Err("验证已被取消".to_string());
            }
        }

        let service = github_service.read().await;
        service
            .validate_pr_issue_link(&pr_url, &issue_url)
            .await
            .map_err(|e| e.to_string())
    };

    let result = match timeout(Duration::from_secs(VALIDATION_TIMEOUT_SECS), validation_future).await {
        Ok(Ok(validation)) => Ok(validation),
        Ok(Err(e)) => Err(e),
        Err(_) => Err(format!("验证超时（{}秒）", VALIDATION_TIMEOUT_SECS)),
    };

    // 清理验证状态
    {
        let mut validating = VALIDATING_TASKS.write().await;
        validating.remove(&task_id_for_validation);
    }

    // 发送验证结果事件
    match &result {
        Ok(validation) => {
            let _ = window.emit("pr-issue-validation-result", serde_json::json!({
                "task_id": task_id,
                "validation": validation,
            }));
        }
        Err(e) => {
            let _ = window.emit("pr-issue-validation-error", serde_json::json!({
                "task_id": task_id,
                "error": e,
            }));
        }
    }

    result
}

/// 取消 PR-Issue 验证
#[tauri::command]
pub async fn cancel_pr_issue_validation(
    window: Window,
    task_id: String,
) -> Result<bool, String> {
    let mut validating = VALIDATING_TASKS.write().await;
    let was_validating = validating.remove(&task_id);

    if was_validating {
        let _ = window.emit("pr-issue-validation-cancelled", serde_json::json!({
            "task_id": task_id,
        }));
    }

    Ok(was_validating)
}

/// 检查是否正在验证
#[tauri::command]
pub async fn is_validating_pr_issue(task_id: String) -> Result<bool, String> {
    let validating = VALIDATING_TASKS.read().await;
    Ok(validating.contains(&task_id))
}

/// 获取任务中的 PR 和 Issue URL
#[tauri::command]
pub async fn get_task_pr_issue_urls(
    state: State<'_, AppState>,
    task_id: String,
) -> Result<serde_json::Value, String> {
    let task = {
        let manager = state.task_manager.read().await;
        manager
            .get_task(&task_id)
            .cloned()
            .ok_or_else(|| "任务不存在".to_string())?
    };

    let metadata = task
        .metadata
        .ok_or_else(|| "任务元数据不存在".to_string())?;

    let pr_url = metadata.extra.get("pr_url").cloned();
    let issue_url = metadata.extra.get("issue_url").cloned();

    Ok(serde_json::json!({
        "pr_url": pr_url,
        "issue_url": issue_url,
    }))
}