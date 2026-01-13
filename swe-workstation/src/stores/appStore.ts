// 应用状态管理
import { create } from 'zustand';
import type { Task, EditorTab, TerminalTab, DockerImage, DockerContainer, PrIssueValidation } from '../types';

interface AppState {
  // 任务相关
  tasks: Task[];
  selectedTaskId: string | null;
  setTasks: (tasks: Task[]) => void;
  addTask: (task: Task) => void;
  updateTask: (taskId: string, updates: Partial<Task>) => void;
  removeTask: (taskId: string) => void;
  selectTask: (taskId: string | null) => void;

  // 编辑器相关
  editorTabs: EditorTab[];
  activeEditorTabId: string | null;
  addEditorTab: (tab: EditorTab) => void;
  closeEditorTab: (tabId: string) => void;
  setActiveEditorTab: (tabId: string) => void;
  updateEditorTab: (tabId: string, updates: Partial<EditorTab>) => void;

  // 终端相关
  terminalTabs: TerminalTab[];
  activeTerminalTabId: string | null;
  addTerminalTab: (tab: TerminalTab) => void;
  closeTerminalTab: (tabId: string) => void;
  setActiveTerminalTab: (tabId: string) => void;

  // Docker相关
  dockerConnected: boolean;
  images: DockerImage[];
  containers: DockerContainer[];
  setDockerConnected: (connected: boolean) => void;
  setImages: (images: DockerImage[]) => void;
  setContainers: (containers: DockerContainer[]) => void;

  // UI状态
  sidebarWidth: number;
  bottomPanelHeight: number;
  activeBottomTab: 'terminal' | 'output' | 'docker';
  setSidebarWidth: (width: number) => void;
  setBottomPanelHeight: (height: number) => void;
  setActiveBottomTab: (tab: 'terminal' | 'output' | 'docker') => void;

  // 测试日志
  testLogs: Map<string, string[]>;
  appendTestLog: (taskId: string, log: string) => void;
  clearTestLogs: (taskId: string) => void;

  // GitHub 相关
  githubToken: string | null;
  prIssueValidations: Map<string, PrIssueValidation>;
  setGithubToken: (token: string | null) => void;
  setPrIssueValidation: (taskId: string, validation: PrIssueValidation) => void;
  getPrIssueValidation: (taskId: string) => PrIssueValidation | undefined;
}

export const useAppStore = create<AppState>((set) => ({
  // 任务
  tasks: [],
  selectedTaskId: null,
  setTasks: (tasks) => set({ tasks }),
  addTask: (task) => set((state) => ({ tasks: [...state.tasks, task] })),
  updateTask: (taskId, updates) => set((state) => ({
    tasks: state.tasks.map(t => t.id === taskId ? { ...t, ...updates } : t)
  })),
  removeTask: (taskId) => set((state) => ({
    tasks: state.tasks.filter(t => t.id !== taskId),
    selectedTaskId: state.selectedTaskId === taskId ? null : state.selectedTaskId
  })),
  selectTask: (taskId) => set({ selectedTaskId: taskId }),

  // 编辑器
  editorTabs: [],
  activeEditorTabId: null,
  addEditorTab: (tab) => set((state) => {
    // 检查是否已存在
    const existing = state.editorTabs.find(t => t.path === tab.path);
    if (existing) {
      return { activeEditorTabId: existing.id };
    }
    return {
      editorTabs: [...state.editorTabs, tab],
      activeEditorTabId: tab.id
    };
  }),
  closeEditorTab: (tabId) => set((state) => {
    const index = state.editorTabs.findIndex(t => t.id === tabId);
    const newTabs = state.editorTabs.filter(t => t.id !== tabId);
    let newActiveId = state.activeEditorTabId;

    if (state.activeEditorTabId === tabId) {
      if (newTabs.length > 0) {
        newActiveId = newTabs[Math.min(index, newTabs.length - 1)].id;
      } else {
        newActiveId = null;
      }
    }

    return { editorTabs: newTabs, activeEditorTabId: newActiveId };
  }),
  setActiveEditorTab: (tabId) => set({ activeEditorTabId: tabId }),
  updateEditorTab: (tabId, updates) => set((state) => ({
    editorTabs: state.editorTabs.map(t => t.id === tabId ? { ...t, ...updates } : t)
  })),

  // 终端
  terminalTabs: [],
  activeTerminalTabId: null,
  addTerminalTab: (tab) => set((state) => ({
    terminalTabs: [...state.terminalTabs, tab],
    activeTerminalTabId: tab.id
  })),
  closeTerminalTab: (tabId) => set((state) => {
    const newTabs = state.terminalTabs.filter(t => t.id !== tabId);
    return {
      terminalTabs: newTabs,
      activeTerminalTabId: newTabs.length > 0 ? newTabs[0].id : null
    };
  }),
  setActiveTerminalTab: (tabId) => set({ activeTerminalTabId: tabId }),

  // Docker
  dockerConnected: false,
  images: [],
  containers: [],
  setDockerConnected: (connected) => set({ dockerConnected: connected }),
  setImages: (images) => set({ images }),
  setContainers: (containers) => set({ containers }),

  // UI
  sidebarWidth: 280,
  bottomPanelHeight: 250,
  activeBottomTab: 'terminal',
  setSidebarWidth: (width) => set({ sidebarWidth: width }),
  setBottomPanelHeight: (height) => set({ bottomPanelHeight: height }),
  setActiveBottomTab: (tab) => set({ activeBottomTab: tab }),

  // 测试日志
  testLogs: new Map(),
  appendTestLog: (taskId, log) => set((state) => {
    const newLogs = new Map(state.testLogs);
    const existing = newLogs.get(taskId) || [];
    newLogs.set(taskId, [...existing, log]);
    return { testLogs: newLogs };
  }),
  clearTestLogs: (taskId) => set((state) => {
    const newLogs = new Map(state.testLogs);
    newLogs.delete(taskId);
    return { testLogs: newLogs };
  }),

  // GitHub
  githubToken: null,
  prIssueValidations: new Map(),
  setGithubToken: (token) => set({ githubToken: token }),
  setPrIssueValidation: (taskId, validation) => set((state) => {
    const newValidations = new Map(state.prIssueValidations);
    newValidations.set(taskId, validation);
    return { prIssueValidations: newValidations };
  }),
  getPrIssueValidation: (taskId) => {
    const state = useAppStore.getState();
    return state.prIssueValidations.get(taskId);
  },
}));
