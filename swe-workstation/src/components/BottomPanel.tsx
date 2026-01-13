// 底部面板 - 终端、输出、Docker
import { useEffect, useRef, useState } from 'react';
import { Terminal as TerminalIcon, FileOutput, Container, ChevronUp, ChevronDown, Trash2, RefreshCw, Square, Play } from 'lucide-react';
import { Terminal } from '@xterm/xterm';
import { FitAddon } from '@xterm/addon-fit';
import '@xterm/xterm/css/xterm.css';
import { useAppStore } from '../stores/appStore';
import { dockerApi } from '../lib/api';

export default function BottomPanel() {
  const {
    bottomPanelHeight,
    activeBottomTab,
    setActiveBottomTab,
    selectedTaskId,
    testLogs,
  } = useAppStore();

  const [collapsed, setCollapsed] = useState(false);

  const tabs = [
    { id: 'terminal' as const, label: '终端', icon: TerminalIcon },
    { id: 'output' as const, label: '输出', icon: FileOutput },
    { id: 'docker' as const, label: 'Docker', icon: Container },
  ];

  return (
    <div
      className="bg-gray-800 border-t border-gray-700 flex flex-col"
      style={{ height: collapsed ? 36 : bottomPanelHeight }}
    >
      {/* Tab栏 */}
      <div className="flex items-center bg-gray-800 border-b border-gray-700">
        {tabs.map(tab => (
          <button
            key={tab.id}
            onClick={() => {
              setActiveBottomTab(tab.id);
              if (collapsed) setCollapsed(false);
            }}
            className={`flex items-center gap-2 px-4 py-2 text-sm ${
              activeBottomTab === tab.id
                ? 'text-white bg-gray-700/50'
                : 'text-gray-400 hover:text-gray-200'
            }`}
          >
            <tab.icon size={14} />
            {tab.label}
          </button>
        ))}

        <div className="flex-1" />

        <button
          onClick={() => setCollapsed(!collapsed)}
          className="p-2 hover:bg-gray-700 text-gray-400"
        >
          {collapsed ? <ChevronUp size={16} /> : <ChevronDown size={16} />}
        </button>
      </div>

      {/* 内容区 */}
      {!collapsed && (
        <div className="flex-1 overflow-hidden">
          {activeBottomTab === 'terminal' && <TerminalPane />}
          {activeBottomTab === 'output' && <OutputPane taskId={selectedTaskId} logs={testLogs} />}
          {activeBottomTab === 'docker' && <DockerPane />}
        </div>
      )}
    </div>
  );
}

// 终端面板
// 使用稳定的会话ID，避免 React StrictMode 双重渲染问题
const TERMINAL_SESSION_ID = 'main-terminal';

function TerminalPane() {
  const terminalRef = useRef<HTMLDivElement>(null);
  const xtermRef = useRef<Terminal | null>(null);
  const fitAddonRef = useRef<FitAddon | null>(null);
  const initializedRef = useRef(false);
  const [connected, setConnected] = useState(false);

  useEffect(() => {
    // 防止 React StrictMode 双重初始化
    if (initializedRef.current || !terminalRef.current) return;
    initializedRef.current = true;

    const terminal = new Terminal({
      theme: {
        background: '#1a1a2e',
        foreground: '#eaeaea',
        cursor: '#eaeaea',
        cursorAccent: '#1a1a2e',
        selectionBackground: '#44475a',
      },
      fontFamily: "'JetBrains Mono', 'Fira Code', Consolas, monospace",
      fontSize: 13,
      cursorBlink: true,
    });

    const fitAddon = new FitAddon();
    terminal.loadAddon(fitAddon);

    terminal.open(terminalRef.current);
    fitAddon.fit();

    xtermRef.current = terminal;
    fitAddonRef.current = fitAddon;

    let cleanupFn: (() => void) | undefined;

    // 连接到后端 PTY
    const connectPty = async () => {
      try {
        const { terminalApi } = await import('../lib/api');
        const { listen } = await import('@tauri-apps/api/event');

        const cols = terminal.cols;
        const rows = terminal.rows;

        console.log('正在创建终端会话:', TERMINAL_SESSION_ID, 'cols:', cols, 'rows:', rows);

        // 监听终端输出
        const unlisten = await listen<{ session_id: string; data: string }>('terminal-output', (event) => {
          if (event.payload.session_id === TERMINAL_SESSION_ID) {
            terminal.write(event.payload.data);
          }
        });

        // 创建终端会话
        await terminalApi.createSession(TERMINAL_SESSION_ID, cols, rows);
        console.log('终端会话创建成功');
        setConnected(true);

        // 监听用户输入
        const inputDisposable = terminal.onData((data) => {
          terminalApi.write(TERMINAL_SESSION_ID, data).catch((err) => {
            console.error('写入终端失败:', err);
          });
        });

        // 监听窗口大小变化
        const handleResize = () => {
          fitAddon.fit();
          terminalApi.resize(TERMINAL_SESSION_ID, terminal.cols, terminal.rows).catch(console.error);
        };
        window.addEventListener('resize', handleResize);

        // 清理函数
        cleanupFn = () => {
          window.removeEventListener('resize', handleResize);
          inputDisposable.dispose();
          unlisten();
          terminalApi.close(TERMINAL_SESSION_ID).catch(console.error);
        };
      } catch (error) {
        console.error('连接终端失败:', error);
        terminal.writeln('\x1b[31m连接终端失败: ' + error + '\x1b[0m');
        terminal.writeln('提示: 请确保后端 PTY 服务正常运行');
      }
    };

    connectPty();

    // 注意：在开发模式下不立即清理，因为 StrictMode 会重新挂载
    // 只有在真正卸载时才清理
    return () => {
      // 延迟清理，避免 StrictMode 的影响
      setTimeout(() => {
        if (!initializedRef.current) return;
        cleanupFn?.();
        terminal.dispose();
        initializedRef.current = false;
      }, 100);
    };
  }, []);

  return <div ref={terminalRef} className="h-full w-full bg-[#1a1a2e]" />;
}

// 输出面板
function OutputPane({ taskId, logs }: { taskId: string | null; logs: Map<string, string[]> }) {
  const outputRef = useRef<HTMLDivElement>(null);
  const taskLogs = taskId ? logs.get(taskId) || [] : [];

  useEffect(() => {
    if (outputRef.current) {
      outputRef.current.scrollTop = outputRef.current.scrollHeight;
    }
  }, [taskLogs]);

  if (!taskId) {
    return (
      <div className="h-full flex items-center justify-center text-gray-500 text-sm">
        选择一个任务查看输出
      </div>
    );
  }

  return (
    <div ref={outputRef} className="h-full overflow-y-auto p-4 font-mono text-sm bg-gray-900">
      {taskLogs.length === 0 ? (
        <div className="text-gray-500">暂无输出日志</div>
      ) : (
        taskLogs.map((log, index) => (
          <div key={index} className="text-gray-300 whitespace-pre-wrap">
            {log}
          </div>
        ))
      )}
    </div>
  );
}

// Docker面板
function DockerPane() {
  const { dockerConnected, images, containers, setImages, setContainers } = useAppStore();
  const [activeTab, setActiveTab] = useState<'images' | 'containers'>('containers');
  const [loading, setLoading] = useState(false);

  const refreshData = async () => {
    if (!dockerConnected) return;
    setLoading(true);
    try {
      const [newImages, newContainers] = await Promise.all([
        dockerApi.listImages(),
        dockerApi.listContainers(true),
      ]);
      setImages(newImages);
      setContainers(newContainers);
    } catch (error) {
      console.error('刷新Docker数据失败:', error);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    if (dockerConnected) {
      refreshData();
    }
  }, [dockerConnected]);

  const handleRemoveImage = async (imageId: string) => {
    if (!confirm(`确定要删除镜像 ${imageId} 吗？`)) return;
    try {
      await dockerApi.removeImage(imageId, false);
      await refreshData();
    } catch (error) {
      // 如果普通删除失败，询问是否强制删除
      if (confirm(`删除失败，是否强制删除？\n错误: ${error}`)) {
        try {
          await dockerApi.removeImage(imageId, true);
          await refreshData();
        } catch (forceError) {
          alert(`强制删除失败: ${forceError}`);
        }
      }
    }
  };

  const handleRemoveContainer = async (containerId: string, isRunning: boolean) => {
    if (!confirm(`确定要删除容器 ${containerId} 吗？`)) return;
    try {
      // 如果容器正在运行，需要强制删除
      await dockerApi.removeContainer(containerId, isRunning);
      await refreshData();
    } catch (error) {
      alert(`删除容器失败: ${error}`);
    }
  };

  const handleStopContainer = async (containerId: string) => {
    try {
      await dockerApi.stopContainer(containerId);
      await refreshData();
    } catch (error) {
      alert(`停止容器失败: ${error}`);
    }
  };

  const handleStartContainer = async (containerId: string) => {
    try {
      await dockerApi.startContainer(containerId);
      await refreshData();
    } catch (error) {
      alert(`启动容器失败: ${error}`);
    }
  };

  if (!dockerConnected) {
    return (
      <div className="h-full flex items-center justify-center text-gray-500 text-sm">
        Docker未连接。请确保Docker Desktop正在运行。
      </div>
    );
  }

  return (
    <div className="h-full flex flex-col">
      {/* 子Tab */}
      <div className="flex border-b border-gray-700">
        <button
          onClick={() => setActiveTab('containers')}
          className={`px-4 py-1.5 text-sm ${
            activeTab === 'containers' ? 'text-white border-b-2 border-blue-500' : 'text-gray-400'
          }`}
        >
          容器 ({containers.length})
        </button>
        <button
          onClick={() => setActiveTab('images')}
          className={`px-4 py-1.5 text-sm ${
            activeTab === 'images' ? 'text-white border-b-2 border-blue-500' : 'text-gray-400'
          }`}
        >
          镜像 ({images.length})
        </button>
        <div className="flex-1" />
        <button
          onClick={refreshData}
          disabled={loading}
          className="px-3 py-1.5 text-gray-400 hover:text-white disabled:opacity-50"
          title="刷新"
        >
          <RefreshCw size={14} className={loading ? 'animate-spin' : ''} />
        </button>
      </div>

      {/* 内容 */}
      <div className="flex-1 overflow-y-auto">
        {activeTab === 'containers' && (
          <table className="w-full text-sm">
            <thead className="bg-gray-800 text-gray-400">
              <tr>
                <th className="text-left px-4 py-2">ID</th>
                <th className="text-left px-4 py-2">名称</th>
                <th className="text-left px-4 py-2">镜像</th>
                <th className="text-left px-4 py-2">状态</th>
                <th className="text-left px-4 py-2">操作</th>
              </tr>
            </thead>
            <tbody>
              {containers.map((container) => (
                <tr key={container.id} className="border-b border-gray-700/50 hover:bg-gray-800/50">
                  <td className="px-4 py-2 font-mono text-gray-400">{container.id}</td>
                  <td className="px-4 py-2 text-gray-300">{container.name}</td>
                  <td className="px-4 py-2 text-gray-400 max-w-[200px] truncate" title={container.image}>
                    {container.image}
                  </td>
                  <td className="px-4 py-2">
                    <span className={`px-2 py-0.5 rounded text-xs ${
                      container.state === 'running'
                        ? 'bg-green-600/20 text-green-400'
                        : 'bg-gray-600/20 text-gray-400'
                    }`}>
                      {container.status}
                    </span>
                  </td>
                  <td className="px-4 py-2">
                    <div className="flex gap-2">
                      {container.state === 'running' ? (
                        <button
                          onClick={() => handleStopContainer(container.id)}
                          className="p-1 text-yellow-400 hover:bg-yellow-400/20 rounded"
                          title="停止"
                        >
                          <Square size={14} />
                        </button>
                      ) : (
                        <button
                          onClick={() => handleStartContainer(container.id)}
                          className="p-1 text-green-400 hover:bg-green-400/20 rounded"
                          title="启动"
                        >
                          <Play size={14} />
                        </button>
                      )}
                      <button
                        onClick={() => handleRemoveContainer(container.id, container.state === 'running')}
                        className="p-1 text-red-400 hover:bg-red-400/20 rounded"
                        title="删除"
                      >
                        <Trash2 size={14} />
                      </button>
                    </div>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}

        {activeTab === 'images' && (
          <table className="w-full text-sm">
            <thead className="bg-gray-800 text-gray-400">
              <tr>
                <th className="text-left px-4 py-2">ID</th>
                <th className="text-left px-4 py-2">标签</th>
                <th className="text-left px-4 py-2">大小</th>
                <th className="text-left px-4 py-2">操作</th>
              </tr>
            </thead>
            <tbody>
              {images.map((image) => (
                <tr key={image.id} className="border-b border-gray-700/50 hover:bg-gray-800/50">
                  <td className="px-4 py-2 font-mono text-gray-400">{image.id}</td>
                  <td className="px-4 py-2 text-gray-300">{image.tags.join(', ') || '<none>'}</td>
                  <td className="px-4 py-2 text-gray-400">{formatBytes(image.size)}</td>
                  <td className="px-4 py-2">
                    <button
                      onClick={() => handleRemoveImage(image.id)}
                      className="p-1 text-red-400 hover:bg-red-400/20 rounded"
                      title="删除"
                    >
                      <Trash2 size={14} />
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
}

function formatBytes(bytes: number): string {
  if (bytes === 0) return '0 B';
  const k = 1024;
  const sizes = ['B', 'KB', 'MB', 'GB'];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + ' ' + sizes[i];
}
