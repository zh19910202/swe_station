// 主应用
import { useEffect } from 'react';
import { listen } from '@tauri-apps/api/event';
import { useAppStore } from './stores/appStore';
import { taskApi, dockerApi } from './lib/api';
import Sidebar from './components/Sidebar';
import EditorPanel from './components/EditorPanel';
import BottomPanel from './components/BottomPanel';
import Toolbar from './components/Toolbar';
import type { TestStatusEvent, TestLogEvent } from './types';

function App() {
  const {
    setTasks,
    updateTask,
    setDockerConnected,
    appendTestLog,
  } = useAppStore();

  // 初始化
  useEffect(() => {
    // 加载任务列表
    taskApi.listTasks()
      .then(setTasks)
      .catch(console.error);

    // 检查Docker状态
    dockerApi.checkStatus()
      .then(setDockerConnected)
      .catch(() => setDockerConnected(false));

    // 监听测试状态事件
    const unlistenStatus = listen<TestStatusEvent>('test-status', (event) => {
      const { task_id, status, message } = event.payload;
      updateTask(task_id, {
        status: status as any,
      });
      appendTestLog(task_id, `[${status.toUpperCase()}] ${message}`);
    });

    // 监听测试日志事件
    const unlistenLog = listen<TestLogEvent>('test-log', (event) => {
      const { task_id, log } = event.payload;
      appendTestLog(task_id, log);
    });

    return () => {
      unlistenStatus.then(fn => fn());
      unlistenLog.then(fn => fn());
    };
  }, []);

  return (
    <div className="h-screen flex flex-col bg-gray-900 text-gray-100">
      {/* 顶部工具栏 */}
      <Toolbar />

      {/* 主内容区 */}
      <div className="flex-1 flex overflow-hidden">
        {/* 左侧边栏 */}
        <Sidebar />

        {/* 主工作区 */}
        <div className="flex-1 flex flex-col overflow-hidden">
          {/* 编辑器区域 */}
          <div className="flex-1 overflow-hidden">
            <EditorPanel />
          </div>

          {/* 底部面板 */}
          <BottomPanel />
        </div>
      </div>

      {/* 状态栏 */}
      <StatusBar />
    </div>
  );
}

// 状态栏组件
function StatusBar() {
  const { dockerConnected, tasks } = useAppStore();
  const runningTasks = tasks.filter(t => t.status === 'building' || t.status === 'testing').length;

  return (
    <div className="h-6 bg-gray-800 border-t border-gray-700 flex items-center px-4 text-xs text-gray-400">
      <div className="flex items-center gap-4">
        <span className="flex items-center gap-1">
          <span className={`w-2 h-2 rounded-full ${dockerConnected ? 'bg-green-500' : 'bg-red-500'}`} />
          Docker: {dockerConnected ? '已连接' : '未连接'}
        </span>
        <span>任务: {tasks.length}</span>
        {runningTasks > 0 && (
          <span className="text-blue-400">运行中: {runningTasks}</span>
        )}
      </div>
      <div className="ml-auto">
        SWE测试工作站 v0.1.0
      </div>
    </div>
  );
}

export default App;
