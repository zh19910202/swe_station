// 服务层
mod archive;
mod docker;
mod github;
mod task_manager;
mod terminal;

pub use archive::ArchiveService;
pub use docker::DockerService;
pub use github::{GitHubService, PrIssueValidation, LinkedIssue};
pub use task_manager::TaskManager;
pub use terminal::TerminalService;

use std::sync::Arc;
use tokio::sync::RwLock;

/// 应用全局状态
pub struct AppState {
    pub task_manager: Arc<RwLock<TaskManager>>,
    pub docker_service: Arc<DockerService>,
    pub archive_service: Arc<ArchiveService>,
    pub github_service: Arc<RwLock<GitHubService>>,
    pub terminal_service: Arc<TerminalService>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            task_manager: Arc::new(RwLock::new(TaskManager::new())),
            docker_service: Arc::new(DockerService::new()),
            archive_service: Arc::new(ArchiveService::new()),
            github_service: Arc::new(RwLock::new(GitHubService::new())),
            terminal_service: Arc::new(TerminalService::new()),
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
