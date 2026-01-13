// 顶部工具栏
import { useState, useEffect } from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import {
  FolderOpen,
  Archive,
  FileArchive,
  Settings,
  Play,
  RefreshCw,
  Hammer,
  Trash2,
  PlayCircle,
  Link,
  Key,
  CheckCircle,
  AlertCircle,
  XCircle,
} from 'lucide-react';
import { useAppStore } from '../stores/appStore';
import { taskApi, fileApi, dockerApi, testApi, githubApi } from '../lib/api';
import { listen } from '@tauri-apps/api/event';

export default function Toolbar() {
  const {
    selectedTaskId,
    tasks,
    addTask,
    removeTask,
    setDockerConnected,
    githubToken,
    setGithubToken,
    setPrIssueValidation,
    getPrIssueValidation
  } = useAppStore();
  const [importing, setImporting] = useState(false);
  const [validating, setValidating] = useState(false);

  const selectedTask = tasks.find(t => t.id === selectedTaskId);
  const validation = selectedTaskId ? getPrIssueValidation(selectedTaskId) : undefined;

  // 监听 GitHub 验证事件
  useEffect(() => {
    const unlisten1 = listen('pr-issue-validation-start', (event) => {
      console.log('开始验证 PR-Issue 关联:', event.payload);
    });

    const unlisten2 = listen('pr-issue-validation-result', (event) => {
      const { task_id, validation } = event.payload as any;
      setPrIssueValidation(task_id, validation);
      setValidating(false);
    });

    const unlisten3 = listen('pr-issue-validation-error', (event) => {
      const { task_id, error } = event.payload as any;
      console.error('验证出错:', error);
      setPrIssueValidation(task_id, {
        is_valid: false,
        pr_number: undefined,
        issue_number: undefined,
        linked_issues: [],
        message: error,
      });
      setValidating(false);
    });

    const unlisten4 = listen('pr-issue-validation-cancelled', (event) => {
      const { task_id } = event.payload as any;
      console.log('验证已取消:', task_id);
      setValidating(false);
    });

    return () => {
      unlisten1.then(f => f());
      unlisten2.then(f => f());
      unlisten3.then(f => f());
      unlisten4.then(f => f());
    };
  }, [setPrIssueValidation]);

  // 初始化 GitHub token
  useEffect(() => {
    if (!githubToken) {
      // TODO: 在设置界面中让用户配置 GitHub token
      console.log('GitHub token 未配置，请在设置中配置');
    }
  }, [githubToken, setGithubToken]);

  // 导入文件夹
  const handleImportFolder = async () => {
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        title: '选择任务包文件夹',
      });

      if (selected) {
        setImporting(true);
        const task = await taskApi.importTask(selected as string);
        addTask(task);
        setImporting(false);
      }
    } catch (error) {
      console.error('导入失败:', error);
      setImporting(false);
    }
  };

  // 导入压缩包
  const handleImportArchive = async () => {
    try {
      const selected = await open({
        directory: false,
        multiple: false,
        title: '选择压缩包',
        filters: [
          { name: '压缩包', extensions: ['zip', 'tar.gz', 'tar', '7z', 'tgz'] }
        ],
      });

      if (selected) {
        setImporting(true);
        // 解压到临时目录然后导入
        const tempDir = `${selected}_extracted`;
        await fileApi.extractArchive(selected as string, tempDir);
        const task = await taskApi.importTask(tempDir);
        addTask(task);
        setImporting(false);
      }
    } catch (error) {
      console.error('导入失败:', error);
      setImporting(false);
    }
  };

  // 刷新Docker状态
  const handleRefreshDocker = async () => {
    try {
      const connected = await dockerApi.checkStatus();
      setDockerConnected(connected);
    } catch {
      setDockerConnected(false);
    }
  };

  // 仅构建镜像
  const handleBuildImage = async () => {
    if (!selectedTaskId) return;
    try {
      await testApi.buildTaskImage(selectedTaskId);
    } catch (error) {
      console.error('构建镜像失败:', error);
    }
  };

  // 仅运行测试
  const handleRunTestOnly = async () => {
    if (!selectedTaskId) return;
    try {
      await testApi.runTestOnly(selectedTaskId);
    } catch (error) {
      console.error('运行测试失败:', error);
    }
  };

  // 完整运行（构建+测试）
  const handleRunTest = async () => {
    if (!selectedTaskId) return;
    try {
      await testApi.runVerification(selectedTaskId);
    } catch (error) {
      console.error('运行测试失败:', error);
    }
  };

  // 删除任务
  const handleDeleteTask = async () => {
    if (!selectedTaskId) return;
    try {
      await taskApi.deleteTask(selectedTaskId);
      removeTask(selectedTaskId);
    } catch (error) {
      console.error('删除任务失败:', error);
    }
  };

  // 验证 PR-Issue 关联
  const handleValidatePrIssue = async () => {
    if (!selectedTaskId) return;
    try {
      setValidating(true);
      // 清除之前的验证结果
      setPrIssueValidation(selectedTaskId, {
        is_valid: false,
        pr_number: undefined,
        issue_number: undefined,
        linked_issues: [],
        message: '正在验证...',
      });
      await githubApi.validatePrIssue(selectedTaskId);
    } catch (error) {
      console.error('验证 PR-Issue 关联失败:', error);
      setValidating(false);
    }
  };

  // 取消验证
  const handleCancelValidation = async () => {
    if (!selectedTaskId) return;
    try {
      await githubApi.cancelValidation(selectedTaskId);
      setValidating(false);
    } catch (error) {
      console.error('取消验证失败:', error);
    }
  };

  // 判断按钮是否禁用
  const isProcessing = selectedTask?.status === 'building' || selectedTask?.status === 'testing';

  return (
    <div className="h-12 bg-gray-800 border-b border-gray-700 flex items-center px-4 gap-2">
      {/* 导入按钮组 */}
      <div className="flex items-center gap-1">
        <button
          onClick={handleImportFolder}
          disabled={importing}
          className="flex items-center gap-2 px-3 py-1.5 bg-blue-600 hover:bg-blue-700 rounded text-sm font-medium disabled:opacity-50"
          title="导入文件夹"
        >
          <FolderOpen size={16} />
          导入文件夹
        </button>

        <button
          onClick={handleImportArchive}
          disabled={importing}
          className="flex items-center gap-2 px-3 py-1.5 bg-gray-700 hover:bg-gray-600 rounded text-sm"
          title="导入压缩包"
        >
          <Archive size={16} />
          解压导入
        </button>
      </div>

      <div className="w-px h-6 bg-gray-600 mx-2" />

      {/* 任务操作 */}
      {selectedTask && (
        <div className="flex items-center gap-1">
          {/* PR-Issue 验证按钮 */}
          <div className="flex items-center">
            <button
              onClick={validating ? handleCancelValidation : handleValidatePrIssue}
              disabled={!githubToken}
              className={`flex items-center gap-2 px-3 py-1.5 rounded text-sm font-medium disabled:opacity-50 ${validating
                  ? 'bg-yellow-600 hover:bg-yellow-700'
                  : validation
                    ? validation.is_valid
                      ? 'bg-green-600 hover:bg-green-700'
                      : 'bg-red-600 hover:bg-red-700'
                    : 'bg-blue-600 hover:bg-blue-700'
                }`}
              title={validating ? '点击取消验证' : '验证 PR 和 Issue 的关联性（30秒超时）'}
            >
              {validating ? (
                <XCircle size={16} />
              ) : validation ? (
                validation.is_valid ? (
                  <CheckCircle size={16} />
                ) : (
                  <AlertCircle size={16} />
                )
              ) : (
                <Link size={16} />
              )}
              {validating ? '取消验证' : validation ? (validation.is_valid ? '已验证' : '未关联') : '验证关联'}
            </button>
          </div>

          <div className="w-px h-6 bg-gray-600 mx-1" />

          {/* 构建镜像按钮 */}
          <button
            onClick={handleBuildImage}
            disabled={isProcessing}
            className="flex items-center gap-2 px-3 py-1.5 bg-orange-600 hover:bg-orange-700 rounded text-sm font-medium disabled:opacity-50"
            title="仅构建Docker镜像"
          >
            <Hammer size={16} />
            构建镜像
          </button>

          {/* 运行测试按钮（需要镜像已存在） */}
          <button
            onClick={handleRunTestOnly}
            disabled={isProcessing}
            className="flex items-center gap-2 px-3 py-1.5 bg-green-600 hover:bg-green-700 rounded text-sm font-medium disabled:opacity-50"
            title="运行测试（需要镜像已构建）"
          >
            <Play size={16} />
            运行测试
          </button>

          {/* 完整运行按钮 */}
          <button
            onClick={handleRunTest}
            disabled={isProcessing}
            className="flex items-center gap-2 px-3 py-1.5 bg-purple-600 hover:bg-purple-700 rounded text-sm font-medium disabled:opacity-50"
            title="完整运行（构建+测试）"
          >
            <PlayCircle size={16} />
            完整运行
          </button>

          <div className="w-px h-6 bg-gray-600 mx-1" />

          {/* 导出按钮 */}
          <button
            className="flex items-center gap-2 px-3 py-1.5 bg-gray-700 hover:bg-gray-600 rounded text-sm"
            title="导出任务包"
          >
            <FileArchive size={16} />
            导出
          </button>

          {/* 删除按钮 */}
          <button
            onClick={handleDeleteTask}
            disabled={isProcessing}
            className="flex items-center gap-2 px-3 py-1.5 bg-red-600 hover:bg-red-700 rounded text-sm font-medium disabled:opacity-50"
            title="删除任务"
          >
            <Trash2 size={16} />
            删除
          </button>
        </div>
      )}

      <div className="flex-1" />

      {/* 右侧工具 */}
      <button
        onClick={handleRefreshDocker}
        className="p-2 hover:bg-gray-700 rounded"
        title="刷新Docker状态"
      >
        <RefreshCw size={18} />
      </button>

      <button
        className="p-2 hover:bg-gray-700 rounded"
        title="设置"
      >
        <Settings size={18} />
      </button>
    </div>
  );
}
