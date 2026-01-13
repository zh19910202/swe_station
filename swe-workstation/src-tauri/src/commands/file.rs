// 文件管理命令
use crate::models::{ArchiveFormat, FileInfo};
use crate::services::AppState;
use chrono::{DateTime, Utc};
use std::fs;
use std::path::PathBuf;
use tauri::State;

/// 列出目录内容
#[tauri::command]
pub async fn list_directory(path: String) -> Result<Vec<FileInfo>, String> {
    let path = PathBuf::from(&path);

    if !path.exists() {
        return Err("目录不存在".to_string());
    }

    let mut entries = Vec::new();

    let read_dir = fs::read_dir(&path).map_err(|e| e.to_string())?;

    for entry in read_dir {
        let entry = entry.map_err(|e| e.to_string())?;
        let metadata = entry.metadata().map_err(|e| e.to_string())?;
        let path = entry.path();

        let modified: Option<DateTime<Utc>> = metadata
            .modified()
            .ok()
            .map(|t| DateTime::from(t));

        let extension = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_string());

        entries.push(FileInfo {
            name: entry.file_name().to_string_lossy().to_string(),
            path: path.to_string_lossy().to_string(),
            is_dir: metadata.is_dir(),
            size: metadata.len(),
            modified,
            extension,
        });
    }

    // 排序：文件夹在前，然后按名称排序
    entries.sort_by(|a, b| {
        match (a.is_dir, b.is_dir) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        }
    });

    Ok(entries)
}

/// 读取文件内容
#[tauri::command]
pub async fn read_file(path: String) -> Result<String, String> {
    fs::read_to_string(&path).map_err(|e| e.to_string())
}

/// 写入文件内容
#[tauri::command]
pub async fn write_file(path: String, content: String) -> Result<(), String> {
    fs::write(&path, content).map_err(|e| e.to_string())
}

/// 创建目录
#[tauri::command]
pub async fn create_directory(path: String) -> Result<(), String> {
    fs::create_dir_all(&path).map_err(|e| e.to_string())
}

/// 删除文件或目录
#[tauri::command]
pub async fn delete_path(path: String) -> Result<(), String> {
    let path = PathBuf::from(&path);

    if path.is_dir() {
        fs::remove_dir_all(&path).map_err(|e| e.to_string())
    } else {
        fs::remove_file(&path).map_err(|e| e.to_string())
    }
}

/// 重命名文件或目录
#[tauri::command]
pub async fn rename_path(old_path: String, new_path: String) -> Result<(), String> {
    fs::rename(&old_path, &new_path).map_err(|e| e.to_string())
}

/// 解压文件
#[tauri::command]
pub async fn extract_archive(
    state: State<'_, AppState>,
    archive_path: String,
    dest_dir: String,
) -> Result<String, String> {
    let archive_path = PathBuf::from(&archive_path);
    let dest_dir = PathBuf::from(&dest_dir);

    state
        .archive_service
        .extract(&archive_path, &dest_dir)
        .map(|p| p.to_string_lossy().to_string())
        .map_err(|e| e.to_string())
}

/// 创建压缩文件
#[tauri::command]
pub async fn create_archive(
    state: State<'_, AppState>,
    source_dir: String,
    output_path: String,
    format: String,
) -> Result<String, String> {
    let source_dir = PathBuf::from(&source_dir);
    let output_path = PathBuf::from(&output_path);

    let format = match format.to_lowercase().as_str() {
        "zip" => ArchiveFormat::Zip,
        "tar.gz" | "tgz" => ArchiveFormat::TarGz,
        "tar" => ArchiveFormat::Tar,
        "7z" => ArchiveFormat::SevenZ,
        _ => return Err("不支持的压缩格式".to_string()),
    };

    state
        .archive_service
        .create(&source_dir, &output_path, format)
        .map(|p| p.to_string_lossy().to_string())
        .map_err(|e| e.to_string())
}

/// 获取文件信息
#[tauri::command]
pub async fn get_file_info(path: String) -> Result<FileInfo, String> {
    let path = PathBuf::from(&path);
    let metadata = fs::metadata(&path).map_err(|e| e.to_string())?;

    let modified: Option<DateTime<Utc>> = metadata
        .modified()
        .ok()
        .map(|t| DateTime::from(t));

    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_string());

    Ok(FileInfo {
        name: path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default(),
        path: path.to_string_lossy().to_string(),
        is_dir: metadata.is_dir(),
        size: metadata.len(),
        modified,
        extension,
    })
}
