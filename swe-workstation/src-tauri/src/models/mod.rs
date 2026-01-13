// 数据模型定义
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 文件信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileInfo {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<DateTime<Utc>>,
    pub extension: Option<String>,
}

/// SWE任务包元数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskMetadata {
    pub instance_id: String,
    pub repo: String,
    pub base_commit: String,
    pub patch: Option<String>,
    pub test_patch: Option<String>,
    pub problem_statement: Option<String>,
    pub hints_text: Option<String>,
    pub created_at: Option<String>,
    #[serde(rename = "FAIL_TO_PASS")]
    pub fail_to_pass: Option<Vec<String>>,
    #[serde(rename = "PASS_TO_PASS")]
    pub pass_to_pass: Option<Vec<String>>,
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

/// 任务包
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub name: String,
    pub path: String,
    pub metadata: Option<TaskMetadata>,
    pub files: Vec<String>,
    pub status: TaskStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 任务状态
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Pending,
    Building,
    ImageBuilt,
    Testing,
    Completed,
    Failed,
}

/// Docker镜像信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DockerImage {
    pub id: String,
    pub tags: Vec<String>,
    pub size: u64,
    pub created: String,
}

/// Docker容器信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DockerContainer {
    pub id: String,
    pub name: String,
    pub image: String,
    pub status: String,
    pub state: String,
    pub created: String,
}

/// 测试结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestResult {
    pub instance_id: String,
    pub patch_is_none: bool,
    pub patch_exists: bool,
    pub patch_successfully_applied: bool,
    pub resolved: bool,
    pub tests_status: TestsStatus,
}

/// 测试状态详情
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestsStatus {
    #[serde(rename = "FAIL_TO_PASS")]
    pub fail_to_pass: TestCategory,
    #[serde(rename = "PASS_TO_PASS")]
    pub pass_to_pass: TestCategory,
    #[serde(rename = "FAIL_TO_FAIL")]
    pub fail_to_fail: TestCategory,
    #[serde(rename = "PASS_TO_FAIL")]
    pub pass_to_fail: TestCategory,
}

/// 测试分类结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestCategory {
    pub success: Vec<String>,
    pub failure: Vec<String>,
}

/// 压缩格式
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ArchiveFormat {
    Zip,
    TarGz,
    Tar,
    SevenZ,
}

impl ArchiveFormat {
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_lowercase().as_str() {
            "zip" => Some(Self::Zip),
            "gz" | "tgz" => Some(Self::TarGz),
            "tar" => Some(Self::Tar),
            "7z" => Some(Self::SevenZ),
            _ => None,
        }
    }

    pub fn extension(&self) -> &str {
        match self {
            Self::Zip => "zip",
            Self::TarGz => "tar.gz",
            Self::Tar => "tar",
            Self::SevenZ => "7z",
        }
    }
}

/// 构建进度
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildProgress {
    pub task_id: String,
    pub stage: BuildStage,
    pub message: String,
    pub progress: Option<f32>,
}

/// 构建阶段
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildStage {
    Preparing,
    Building,
    Testing,
    Completed,
    Failed,
}

/// 命令执行结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResult {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<i32>,
}
