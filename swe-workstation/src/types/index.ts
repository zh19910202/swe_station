// 类型定义

export interface FileInfo {
  name: string;
  path: string;
  is_dir: boolean;
  size: number;
  modified: string | null;
  extension: string | null;
}

export interface TaskMetadata {
  instance_id: string;
  repo: string;
  base_commit: string;
  patch?: string;
  test_patch?: string;
  problem_statement?: string;
  hints_text?: string;
  created_at?: string;
  FAIL_TO_PASS?: string[];
  PASS_TO_PASS?: string[];
  [key: string]: unknown;
}

export interface Task {
  id: string;
  name: string;
  path: string;
  metadata: TaskMetadata | null;
  files: string[];
  status: TaskStatus;
  created_at: string;
  updated_at: string;
}

export type TaskStatus = 'pending' | 'building' | 'image_built' | 'testing' | 'completed' | 'failed';

export interface DockerImage {
  id: string;
  tags: string[];
  size: number;
  created: string;
}

export interface DockerContainer {
  id: string;
  name: string;
  image: string;
  status: string;
  state: string;
  created: string;
}

export interface TestResult {
  instance_id: string;
  patch_is_none: boolean;
  patch_exists: boolean;
  patch_successfully_applied: boolean;
  resolved: boolean;
  tests_status: TestsStatus;
}

export interface TestsStatus {
  FAIL_TO_PASS: TestCategory;
  PASS_TO_PASS: TestCategory;
  FAIL_TO_FAIL: TestCategory;
  PASS_TO_FAIL: TestCategory;
}

export interface TestCategory {
  success: string[];
  failure: string[];
}

export interface CommandResult {
  success: boolean;
  stdout: string;
  stderr: string;
  exit_code: number | null;
}

export type ArchiveFormat = 'zip' | 'tar.gz' | 'tar' | '7z';

export interface TestStatusEvent {
  task_id: string;
  status: string;
  message: string;
}

export interface TestLogEvent {
  task_id: string;
  log: string;
}

// 编辑器Tab
export interface EditorTab {
  id: string;
  taskId: string;
  filename: string;
  path: string;
  content: string;
  language: string;
  isDirty: boolean;
}

// 终端Tab
export interface TerminalTab {
  id: string;
  name: string;
  containerId?: string;
}

// GitHub 相关类型
export interface PrIssueValidation {
  is_valid: boolean;
  pr_number?: number;
  issue_number?: number;
  linked_issues: LinkedIssue[];
  message: string;
}

export interface LinkedIssue {
  number: number;
  url: string;
}

// GitHub 验证事件
export interface PrIssueValidationStartEvent {
  task_id: string;
  pr_url: string;
  issue_url: string;
}

export interface PrIssueValidationResultEvent {
  task_id: string;
  validation: PrIssueValidation;
}
