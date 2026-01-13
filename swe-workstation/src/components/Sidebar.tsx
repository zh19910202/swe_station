// 左侧边栏 - 任务列表
import { useState } from 'react';
import {
  FolderOpen,
  FileText,
  FileCode,
  ChevronRight,
  ChevronDown,
  Trash2,
} from 'lucide-react';
import { useAppStore } from '../stores/appStore';
import { taskApi, fileApi } from '../lib/api';
import type { Task } from '../types';

export default function Sidebar() {
  const { tasks, selectedTaskId, selectTask, removeTask, updateTask, addEditorTab, closeEditorTab, editorTabs, sidebarWidth } = useAppStore();

  // 删除任务文件
  const handleDeleteFile = async (task: Task, filename: string) => {
    try {
      const filePath = `${task.path}/${filename}`;
      await fileApi.deletePath(filePath);

      // 更新任务的文件列表
      const updatedFiles = task.files.filter(f => f !== filename);
      updateTask(task.id, { ...task, files: updatedFiles });

      // 关闭对应的编辑器标签页
      const tabId = `${task.id}-${filename}`;
      const tab = editorTabs.find(t => t.id === tabId);
      if (tab) {
        closeEditorTab(tabId);
      }
    } catch (error) {
      console.error('删除文件失败:', error);
      alert(`删除文件失败: ${error}`);
    }
  };

  return (
    <div
      className="bg-gray-800 border-r border-gray-700 flex flex-col"
      style={{ width: sidebarWidth }}
    >
      {/* 任务列表头部 */}
      <div className="h-10 flex items-center justify-between px-4 border-b border-gray-700">
        <span className="text-sm font-medium text-gray-300">任务列表</span>
        <span className="text-xs text-gray-500">{tasks.length}个任务</span>
      </div>

      {/* 任务列表 */}
      <div className="flex-1 overflow-y-auto">
        {tasks.length === 0 ? (
          <div className="p-4 text-center text-gray-500 text-sm">
            暂无任务<br />
            点击"导入文件夹"添加任务
          </div>
        ) : (
          tasks.map(task => (
            <TaskItem
              key={task.id}
              task={task}
              isSelected={task.id === selectedTaskId}
              onSelect={() => selectTask(task.id)}
              onDelete={async () => {
                await taskApi.deleteTask(task.id);
                removeTask(task.id);
              }}
              onOpenFile={async (filename) => {
                const content = await fileApi.readFile(`${task.path}/${filename}`);
                addEditorTab({
                  id: `${task.id}-${filename}`,
                  taskId: task.id,
                  filename,
                  path: `${task.path}/${filename}`,
                  content,
                  language: getLanguageFromFilename(filename),
                  isDirty: false,
                });
              }}
              onDeleteFile={(filename) => handleDeleteFile(task, filename)}
            />
          ))
        )}
      </div>

      {/* 选中任务的元数据 */}
      {selectedTaskId && (
        <TaskMetadataPanel taskId={selectedTaskId} />
      )}
    </div>
  );
}

// 任务项组件
function TaskItem({
  task,
  isSelected,
  onSelect,
  onDelete,
  onOpenFile,
  onDeleteFile,
}: {
  task: Task;
  isSelected: boolean;
  onSelect: () => void;
  onDelete: () => void;
  onOpenFile: (filename: string) => void;
  onDeleteFile: (filename: string) => void;
}) {
  const [expanded, setExpanded] = useState(false);
  const [hoveredFile, setHoveredFile] = useState<string | null>(null);

  const statusColors: Record<string, string> = {
    pending: 'bg-gray-600',
    building: 'bg-yellow-600',
    testing: 'bg-blue-600',
    completed: 'bg-green-600',
    failed: 'bg-red-600',
  };

  return (
    <div className={`border-b border-gray-700/50 ${isSelected ? 'bg-gray-700/50' : ''}`}>
      {/* 任务头部 */}
      <div
        className="flex items-center gap-2 px-2 py-2 hover:bg-gray-700/30 cursor-pointer"
        onClick={() => {
          onSelect();
          setExpanded(!expanded);
        }}
      >
        {expanded ? (
          <ChevronDown size={16} className="text-gray-400" />
        ) : (
          <ChevronRight size={16} className="text-gray-400" />
        )}
        <FolderOpen size={16} className="text-yellow-500" />
        <span className="flex-1 text-sm truncate">{task.name}</span>
        <span className={`w-2 h-2 rounded-full ${statusColors[task.status]}`} />
        <button
          onClick={(e) => {
            e.stopPropagation();
            onDelete();
          }}
          className="p-1 hover:bg-gray-600 rounded opacity-0 group-hover:opacity-100"
        >
          <Trash2 size={14} className="text-gray-400" />
        </button>
      </div>

      {/* 文件列表 */}
      {expanded && (
        <div className="pl-6 pb-2">
          {task.files.map(file => (
            <div
              key={file}
              className="flex items-center gap-2 px-2 py-1 hover:bg-gray-700/30 cursor-pointer text-sm text-gray-300 group"
              onMouseEnter={() => setHoveredFile(file)}
              onMouseLeave={() => setHoveredFile(null)}
              onClick={() => onOpenFile(file)}
            >
              <FileIcon filename={file} />
              <span className="truncate flex-1">{file}</span>
              {hoveredFile === file && (
                <button
                  onClick={(e) => {
                    e.stopPropagation();
                    if (confirm(`确定要删除文件 "${file}" 吗？`)) {
                      onDeleteFile(file);
                    }
                  }}
                  className="p-1 hover:bg-red-600/50 rounded"
                  title="删除文件"
                >
                  <Trash2 size={12} className="text-gray-400 hover:text-red-400" />
                </button>
              )}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

// 文件图标
function FileIcon({ filename }: { filename: string }) {
  const ext = filename.split('.').pop()?.toLowerCase();

  const iconMap: Record<string, { icon: typeof FileText; color: string }> = {
    py: { icon: FileCode, color: 'text-yellow-500' },
    json: { icon: FileCode, color: 'text-yellow-400' },
    patch: { icon: FileText, color: 'text-green-500' },
    sh: { icon: FileText, color: 'text-purple-400' },
    dockerfile: { icon: FileCode, color: 'text-blue-400' },
  };

  const { icon: Icon, color } = iconMap[ext || ''] || iconMap['dockerfile'] || { icon: FileText, color: 'text-gray-400' };

  // 特殊处理 Dockerfile
  if (filename.toLowerCase() === 'dockerfile') {
    return <FileCode size={14} className="text-blue-400" />;
  }

  return <Icon size={14} className={color} />;
}

// 任务元数据面板
function TaskMetadataPanel({ taskId }: { taskId: string }) {
  const { tasks } = useAppStore();
  const task = tasks.find(t => t.id === taskId);

  if (!task?.metadata) return null;

  const { metadata } = task;

  return (
    <div className="border-t border-gray-700 p-3 bg-gray-800/50">
      <div className="text-xs text-gray-400 mb-2">任务信息</div>
      <div className="space-y-1 text-xs">
        <div className="flex">
          <span className="text-gray-500 w-16">ID:</span>
          <span className="text-gray-300 truncate flex-1" title={metadata.instance_id}>
            {metadata.instance_id}
          </span>
        </div>
        <div className="flex">
          <span className="text-gray-500 w-16">仓库:</span>
          <span className="text-gray-300 truncate flex-1">{metadata.repo}</span>
        </div>
        <div className="flex">
          <span className="text-gray-500 w-16">Commit:</span>
          <span className="text-gray-300 font-mono">{metadata.base_commit?.slice(0, 8)}</span>
        </div>
      </div>
    </div>
  );
}

// 根据文件名获取语言
function getLanguageFromFilename(filename: string): string {
  const ext = filename.split('.').pop()?.toLowerCase();
  const langMap: Record<string, string> = {
    py: 'python',
    js: 'javascript',
    ts: 'typescript',
    json: 'json',
    sh: 'shell',
    bash: 'shell',
    dockerfile: 'dockerfile',
    patch: 'diff',
    diff: 'diff',
    md: 'markdown',
    yml: 'yaml',
    yaml: 'yaml',
  };

  if (filename.toLowerCase() === 'dockerfile') return 'dockerfile';
  return langMap[ext || ''] || 'plaintext';
}
