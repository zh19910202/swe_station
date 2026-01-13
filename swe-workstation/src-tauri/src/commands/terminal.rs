// 终端命令
use crate::services::AppState;
use tauri::{Emitter, State, Window};

/// 创建终端会话
#[tauri::command]
pub async fn create_terminal_session(
    state: State<'_, AppState>,
    window: Window,
    session_id: String,
    cols: u16,
    rows: u16,
) -> Result<(), String> {
    println!("创建终端会话: {} ({}x{})", session_id, cols, rows);

    // 创建会话并获取输出接收器
    let mut output_rx = state
        .terminal_service
        .create_session(session_id.clone(), cols, rows)
        .map_err(|e| {
            println!("创建终端会话失败: {}", e);
            e.to_string()
        })?;

    println!("终端会话创建成功，启动输出转发任务");

    // 启动后台任务转发终端输出到前端
    let session_id_clone = session_id.clone();
    tokio::spawn(async move {
        println!("终端输出转发任务已启动");
        while let Some(data) = output_rx.recv().await {
            let text = String::from_utf8_lossy(&data).to_string();
            println!("收到终端输出: {} 字节", data.len());
            let _ = window.emit(
                "terminal-output",
                serde_json::json!({
                    "session_id": session_id_clone,
                    "data": text
                }),
            );
        }
        println!("终端输出转发任务结束");
    });

    Ok(())
}

/// 向终端写入数据
#[tauri::command]
pub async fn write_to_terminal(
    state: State<'_, AppState>,
    session_id: String,
    data: String,
) -> Result<(), String> {
    println!("写入终端: {} - {} 字节", session_id, data.len());
    state
        .terminal_service
        .write_to_session(&session_id, data.as_bytes())
        .map_err(|e| {
            println!("写入终端失败: {}", e);
            e.to_string()
        })
}

/// 调整终端大小
#[tauri::command]
pub async fn resize_terminal(
    state: State<'_, AppState>,
    session_id: String,
    cols: u16,
    rows: u16,
) -> Result<(), String> {
    state
        .terminal_service
        .resize_session(&session_id, cols, rows)
        .map_err(|e| e.to_string())
}

/// 关闭终端会话
#[tauri::command]
pub async fn close_terminal_session(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<(), String> {
    state
        .terminal_service
        .close_session(&session_id)
        .map_err(|e| e.to_string())
}
