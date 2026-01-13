// Tauri API封装
import { invoke } from '@tauri-apps/api/core';
import type {
  FileInfo,
  Task,
  TaskMetadata,
  DockerImage,
  DockerContainer,
  CommandResult,
  ArchiveFormat,
  PrIssueValidation,
} from '../types';

// 文件管理API
export const fileApi = {
  listDirectory: (path: string): Promise<FileInfo[]> =>
    invoke('list_directory', { path }),

  readFile: (path: string): Promise<string> =>
    invoke('read_file', { path }),

  writeFile: (path: string, content: string): Promise<void> =>
    invoke('write_file', { path, content }),

  createDirectory: (path: string): Promise<void> =>
    invoke('create_directory', { path }),

  deletePath: (path: string): Promise<void> =>
    invoke('delete_path', { path }),

  renamePath: (oldPath: string, newPath: string): Promise<void> =>
    invoke('rename_path', { oldPath, newPath }),

  extractArchive: (archivePath: string, destDir: string): Promise<string> =>
    invoke('extract_archive', { archivePath, destDir }),

  createArchive: (sourceDir: string, outputPath: string, format: ArchiveFormat): Promise<string> =>
    invoke('create_archive', { sourceDir, outputPath, format }),

  getFileInfo: (path: string): Promise<FileInfo> =>
    invoke('get_file_info', { path }),
};

// 任务管理API
export const taskApi = {
  listTasks: (): Promise<Task[]> =>
    invoke('list_tasks'),

  importTask: (sourcePath: string): Promise<Task> =>
    invoke('import_task', { sourcePath }),

  getTaskDetail: (taskId: string): Promise<Task> =>
    invoke('get_task_detail', { taskId }),

  updateTaskMetadata: (taskId: string, metadata: TaskMetadata): Promise<void> =>
    invoke('update_task_metadata', { taskId, metadata }),

  deleteTask: (taskId: string): Promise<void> =>
    invoke('delete_task', { taskId }),

  exportTask: (taskId: string, outputPath: string, format: ArchiveFormat): Promise<string> =>
    invoke('export_task', { taskId, outputPath, format }),
};

// Docker API
export const dockerApi = {
  checkStatus: (): Promise<boolean> =>
    invoke('check_docker_status'),

  listImages: (): Promise<DockerImage[]> =>
    invoke('list_images'),

  removeImage: (imageId: string, force: boolean = false): Promise<void> =>
    invoke('remove_image', { imageId, force }),

  buildImage: (dockerfilePath: string, tag: string): Promise<string> =>
    invoke('build_image', { dockerfilePath, tag }),

  listContainers: (all: boolean = false): Promise<DockerContainer[]> =>
    invoke('list_containers', { all }),

  createContainer: (name: string, image: string, workingDir?: string): Promise<string> =>
    invoke('create_container', { name, image, workingDir }),

  startContainer: (containerId: string): Promise<void> =>
    invoke('start_container', { containerId }),

  stopContainer: (containerId: string): Promise<void> =>
    invoke('stop_container', { containerId }),

  removeContainer: (containerId: string, force: boolean = false): Promise<void> =>
    invoke('remove_container', { containerId, force }),

  getContainerLogs: (containerId: string, tail?: number): Promise<string> =>
    invoke('get_container_logs', { containerId, tail }),

  execInContainer: (containerId: string, command: string[]): Promise<CommandResult> =>
    invoke('exec_in_container', { containerId, command }),
};

// 测试执行API
export const testApi = {
  runVerification: (taskId: string): Promise<void> =>
    invoke('run_verification', { taskId }),

  getTestStatus: (taskId: string): Promise<boolean> =>
    invoke('get_test_status', { taskId }),

  stopTest: (taskId: string): Promise<void> =>
    invoke('stop_test', { taskId }),

  // 仅构建镜像（异步，立即返回）
  buildTaskImage: (taskId: string): Promise<void> =>
    invoke('build_task_image', { taskId }),

  // 仅运行测试（需要镜像已存在）
  runTestOnly: (taskId: string): Promise<void> =>
    invoke('run_test_only', { taskId }),

  // 检查任务镜像是否存在
  checkTaskImage: (taskId: string): Promise<boolean> =>
    invoke('check_task_image', { taskId }),
};

// GitHub API
export const githubApi = {
  // 设置 GitHub Token
  setToken: (token: string): Promise<void> =>
    invoke('set_github_token', { token }),

  // 验证 PR 和 Issue 关联性
  validatePrIssue: (taskId: string): Promise<PrIssueValidation> =>
    invoke('validate_pr_issue', { taskId }),

  // 取消 PR-Issue 验证
  cancelValidation: (taskId: string): Promise<boolean> =>
    invoke('cancel_pr_issue_validation', { taskId }),

  // 检查是否正在验证
  isValidating: (taskId: string): Promise<boolean> =>
    invoke('is_validating_pr_issue', { taskId }),

  // 获取任务中的 PR 和 Issue URL
  getTaskPrIssueUrls: (taskId: string): Promise<{ pr_url?: string; issue_url?: string }> =>
    invoke('get_task_pr_issue_urls', { taskId }),
};

// 终端 API
export const terminalApi = {
  // 创建终端会话
  createSession: (sessionId: string, cols: number, rows: number): Promise<void> =>
    invoke('create_terminal_session', { sessionId, cols, rows }),

  // 向终端写入数据
  write: (sessionId: string, data: string): Promise<void> =>
    invoke('write_to_terminal', { sessionId, data }),

  // 调整终端大小
  resize: (sessionId: string, cols: number, rows: number): Promise<void> =>
    invoke('resize_terminal', { sessionId, cols, rows }),

  // 关闭终端会话
  close: (sessionId: string): Promise<void> =>
    invoke('close_terminal_session', { sessionId }),
};
