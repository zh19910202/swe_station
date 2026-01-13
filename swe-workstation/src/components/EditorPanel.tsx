// 编辑器面板
import { useCallback } from 'react';
import Editor from '@monaco-editor/react';
import { X, Save } from 'lucide-react';
import { useAppStore } from '../stores/appStore';
import { fileApi } from '../lib/api';

export default function EditorPanel() {
  const {
    editorTabs,
    activeEditorTabId,
    setActiveEditorTab,
    closeEditorTab,
    updateEditorTab,
  } = useAppStore();

  const activeTab = editorTabs.find(t => t.id === activeEditorTabId);

  // 保存文件
  const handleSave = useCallback(async () => {
    if (!activeTab) return;
    try {
      await fileApi.writeFile(activeTab.path, activeTab.content);
      updateEditorTab(activeTab.id, { isDirty: false });
    } catch (error) {
      console.error('保存失败:', error);
    }
  }, [activeTab, updateEditorTab]);

  // 处理内容变化
  const handleContentChange = useCallback((value: string | undefined) => {
    if (!activeTab || value === undefined) return;
    updateEditorTab(activeTab.id, {
      content: value,
      isDirty: value !== activeTab.content,
    });
  }, [activeTab, updateEditorTab]);

  // 键盘快捷键
  const handleEditorMount = useCallback((editor: any, monaco: any) => {
    // Ctrl+S 保存
    editor.addCommand(monaco.KeyMod.CtrlCmd | monaco.KeyCode.KeyS, handleSave);
  }, [handleSave]);

  if (editorTabs.length === 0) {
    return (
      <div className="h-full flex items-center justify-center text-gray-500">
        <div className="text-center">
          <p className="text-lg mb-2">没有打开的文件</p>
          <p className="text-sm">从左侧任务列表中选择文件进行编辑</p>
        </div>
      </div>
    );
  }

  return (
    <div className="h-full flex flex-col bg-gray-900">
      {/* Tab栏 */}
      <div className="flex bg-gray-800 border-b border-gray-700 overflow-x-auto">
        {editorTabs.map(tab => (
          <div
            key={tab.id}
            className={`flex items-center gap-2 px-3 py-2 border-r border-gray-700 cursor-pointer min-w-0 ${
              tab.id === activeEditorTabId
                ? 'bg-gray-900 text-white'
                : 'text-gray-400 hover:bg-gray-700/50'
            }`}
            onClick={() => setActiveEditorTab(tab.id)}
          >
            <span className="truncate text-sm">
              {tab.isDirty && <span className="text-yellow-500 mr-1">●</span>}
              {tab.filename}
            </span>
            <button
              onClick={(e) => {
                e.stopPropagation();
                closeEditorTab(tab.id);
              }}
              className="p-0.5 hover:bg-gray-600 rounded"
            >
              <X size={14} />
            </button>
          </div>
        ))}
      </div>

      {/* 编辑器工具栏 */}
      {activeTab && (
        <div className="flex items-center gap-2 px-4 py-1 bg-gray-800/50 border-b border-gray-700 text-xs text-gray-400">
          <span className="truncate flex-1">{activeTab.path}</span>
          <button
            onClick={handleSave}
            disabled={!activeTab.isDirty}
            className="flex items-center gap-1 px-2 py-1 hover:bg-gray-700 rounded disabled:opacity-50"
          >
            <Save size={12} />
            保存
          </button>
        </div>
      )}

      {/* Monaco编辑器 */}
      <div className="flex-1">
        {activeTab && (
          <Editor
            height="100%"
            language={activeTab.language}
            value={activeTab.content}
            onChange={handleContentChange}
            onMount={handleEditorMount}
            theme="vs-dark"
            options={{
              fontSize: 14,
              fontFamily: "'JetBrains Mono', 'Fira Code', Consolas, monospace",
              minimap: { enabled: true },
              scrollBeyondLastLine: false,
              wordWrap: 'on',
              lineNumbers: 'on',
              renderWhitespace: 'selection',
              tabSize: 4,
              insertSpaces: true,
              automaticLayout: true,
            }}
          />
        )}
      </div>
    </div>
  );
}
