// 任务包管理器
use crate::models::{Task, TaskMetadata, TaskStatus};
use anyhow::{Context, Result};
use chrono::Utc;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;
use walkdir::WalkDir;

pub struct TaskManager {
    tasks: HashMap<String, Task>,
    workspace_dir: PathBuf,
}

impl TaskManager {
    pub fn new() -> Self {
        let workspace_dir = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("swe-workstation")
            .join("tasks");

        // 确保工作目录存在
        let _ = fs::create_dir_all(&workspace_dir);

        Self {
            tasks: HashMap::new(),
            workspace_dir,
        }
    }

    /// 获取工作目录
    pub fn workspace_dir(&self) -> &Path {
        &self.workspace_dir
    }

    /// 设置工作目录
    pub fn set_workspace_dir(&mut self, path: PathBuf) {
        self.workspace_dir = path;
        let _ = fs::create_dir_all(&self.workspace_dir);
    }

    /// 扫描并加载任务
    pub fn scan_tasks(&mut self) -> Result<Vec<Task>> {
        self.tasks.clear();

        if !self.workspace_dir.exists() {
            return Ok(vec![]);
        }

        for entry in fs::read_dir(&self.workspace_dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_dir() {
                if let Ok(task) = self.load_task_from_dir(&path) {
                    self.tasks.insert(task.id.clone(), task);
                }
            }
        }

        Ok(self.tasks.values().cloned().collect())
    }

    /// 从目录加载任务
    fn load_task_from_dir(&self, dir: &Path) -> Result<Task> {
        let name = dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        // 查找元数据JSON文件
        let metadata = self.find_and_load_metadata(dir)?;

        // 列出所有文件
        let files: Vec<String> = WalkDir::new(dir)
            .max_depth(2)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_file())
            .filter_map(|e| {
                e.path()
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|s| s.to_string())
            })
            .collect();

        let id = metadata
            .as_ref()
            .map(|m| m.instance_id.clone())
            .unwrap_or_else(|| Uuid::new_v4().to_string());

        let now = Utc::now();

        Ok(Task {
            id,
            name,
            path: dir.to_string_lossy().to_string(),
            metadata,
            files,
            status: TaskStatus::Pending,
            created_at: now,
            updated_at: now,
        })
    }

    /// 查找并加载元数据
    fn find_and_load_metadata(&self, dir: &Path) -> Result<Option<TaskMetadata>> {
        // 查找JSON文件
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_file() {
                if let Some(ext) = path.extension() {
                    if ext == "json" {
                        let content = fs::read_to_string(&path)?;
                        if let Ok(metadata) = serde_json::from_str::<TaskMetadata>(&content) {
                            return Ok(Some(metadata));
                        }
                    }
                }
            }
        }

        Ok(None)
    }

    /// 导入任务包
    pub fn import_task(&mut self, source_path: &Path) -> Result<Task> {
        let name = source_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("imported_task")
            .to_string();

        let dest_dir = self.workspace_dir.join(&name);

        // 如果目标已存在，添加时间戳
        let dest_dir = if dest_dir.exists() {
            let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
            self.workspace_dir.join(format!("{}_{}", name, timestamp))
        } else {
            dest_dir
        };

        // 复制文件夹
        self.copy_dir_all(source_path, &dest_dir)?;

        // 加载任务
        let task = self.load_task_from_dir(&dest_dir)?;
        self.tasks.insert(task.id.clone(), task.clone());

        Ok(task)
    }

    /// 递归复制目录
    fn copy_dir_all(&self, src: &Path, dst: &Path) -> Result<()> {
        fs::create_dir_all(dst)?;

        for entry in fs::read_dir(src)? {
            let entry = entry?;
            let src_path = entry.path();
            let dst_path = dst.join(entry.file_name());

            if src_path.is_dir() {
                self.copy_dir_all(&src_path, &dst_path)?;
            } else {
                fs::copy(&src_path, &dst_path)?;
            }
        }

        Ok(())
    }

    /// 获取任务
    pub fn get_task(&self, task_id: &str) -> Option<&Task> {
        self.tasks.get(task_id)
    }

    /// 获取所有任务
    pub fn get_all_tasks(&self) -> Vec<&Task> {
        self.tasks.values().collect()
    }

    /// 更新任务元数据
    pub fn update_metadata(&mut self, task_id: &str, metadata: TaskMetadata) -> Result<()> {
        let task = self.tasks.get_mut(task_id).context("任务不存在")?;

        // 找到并更新JSON文件
        let task_dir = PathBuf::from(&task.path);
        for entry in fs::read_dir(&task_dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_file() && path.extension().map_or(false, |e| e == "json") {
                let content = serde_json::to_string_pretty(&metadata)?;
                fs::write(&path, content)?;
                break;
            }
        }

        task.metadata = Some(metadata);
        task.updated_at = Utc::now();

        Ok(())
    }

    /// 删除任务
    pub fn delete_task(&mut self, task_id: &str) -> Result<()> {
        let task = self.tasks.remove(task_id).context("任务不存在")?;

        // 删除任务目录
        let task_dir = PathBuf::from(&task.path);
        if task_dir.exists() {
            fs::remove_dir_all(&task_dir)?;
        }

        Ok(())
    }

    /// 更新任务状态
    pub fn update_status(&mut self, task_id: &str, status: TaskStatus) -> Result<()> {
        let task = self.tasks.get_mut(task_id).context("任务不存在")?;
        task.status = status;
        task.updated_at = Utc::now();
        Ok(())
    }

    /// 读取任务文件
    pub fn read_task_file(&self, task_id: &str, filename: &str) -> Result<String> {
        let task = self.tasks.get(task_id).context("任务不存在")?;
        let file_path = PathBuf::from(&task.path).join(filename);
        let content = fs::read_to_string(&file_path)?;
        Ok(content)
    }

    /// 写入任务文件
    pub fn write_task_file(&self, task_id: &str, filename: &str, content: &str) -> Result<()> {
        let task = self.tasks.get(task_id).context("任务不存在")?;
        let file_path = PathBuf::from(&task.path).join(filename);
        fs::write(&file_path, content)?;
        Ok(())
    }
}

impl Default for TaskManager {
    fn default() -> Self {
        Self::new()
    }
}
