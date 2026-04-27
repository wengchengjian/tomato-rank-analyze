import { defineStore } from "pinia";
import { ref, computed, reactive } from "vue";
import type { DownloadTask, Chapter } from "@/types";

export const useDownloadStore = defineStore("download", () => {
  const tasks = reactive<DownloadTask[]>([]);
  const isPanelOpen = ref(false);

  const activeTasks = computed(() =>
    tasks.filter((t) => t.status === "downloading"),
  );
  const hasActiveTasks = computed(() => activeTasks.value.length > 0);

  function patchTask(taskId: string, patch: Partial<DownloadTask>) {
    const idx = tasks.findIndex((t) => t.id === taskId);
    if (idx !== -1) {
      tasks[idx] = { ...tasks[idx], ...patch };
    }
  }

  function togglePanel() {
    isPanelOpen.value = !isPanelOpen.value;
  }

  async function addTask(
    bookTitle: string,
    chapters: Chapter[],
    cookie: string,
    defaultDir: string,
  ) {
    const sortedChapters = [...chapters].sort((a, b) => a.index - b.index);
    const task: DownloadTask = {
      id: `dl_${Date.now()}_${Math.random().toString(36).slice(2, 8)}`,
      bookTitle,
      totalChapters: sortedChapters.length,
      completedChapters: 0,
      status: "pending",
    };

    tasks.unshift(task);

    executeTask(task, sortedChapters, cookie, defaultDir);
  }

  async function executeTask(
    task: DownloadTask,
    chapters: Chapter[],
    cookie: string,
    defaultDir: string,
  ) {
    patchTask(task.id, { status: "downloading" });

    try {
      const { invoke } = await import("@tauri-apps/api/core");
      const { listen } = await import("@tauri-apps/api/event");

      const unlisten = await listen<{
        task_id: string;
        completed: number;
        total: number;
      }>("download-progress", (event) => {
        if (event.payload.task_id === task.id) {
          patchTask(task.id, {
            completedChapters: event.payload.completed,
          });
        }
      });

      let savePath: string;
      if (defaultDir) {
        const sanitized = task.bookTitle.replace(/[\\/:*?"<>|]/g, "_");
        savePath = `${defaultDir}\\${sanitized}.txt`;
      } else {
        const { save } = await import("@tauri-apps/plugin-dialog");
        const selected = await save({
          defaultPath: `${task.bookTitle}.txt`,
          filters: [{ name: "Text", extensions: ["txt"] }],
        });
        if (!selected) {
          patchTask(task.id, {
            status: "error",
            errorMessage: "用户取消保存",
          });
          unlisten();
          return;
        }
        savePath = selected;
      }

      const chapterIds = chapters.map((c) => c.id);
      const chapterTitles: Record<string, string> = {};
      chapters.forEach((c) => {
        chapterTitles[c.id] = c.title;
      });

      await invoke("download_book", {
        taskId: task.id,
        bookTitle: task.bookTitle,
        chapterIds,
        chapterTitles,
        cookie: cookie || null,
        savePath,
      });

      patchTask(task.id, {
        status: "completed",
        completedChapters: task.totalChapters,
      });
      unlisten();
    } catch (e) {
      patchTask(task.id, {
        status: "error",
        errorMessage: e instanceof Error ? e.message : String(e),
      });
    }
  }

  function removeTask(taskId: string) {
    const idx = tasks.findIndex((t) => t.id === taskId);
    if (idx !== -1) tasks.splice(idx, 1);
  }

  function clearCompleted() {
    for (let i = tasks.length - 1; i >= 0; i--) {
      if (tasks[i].status === "completed" || tasks[i].status === "error") {
        tasks.splice(i, 1);
      }
    }
  }

  return {
    tasks,
    isPanelOpen,
    activeTasks,
    hasActiveTasks,
    togglePanel,
    addTask,
    removeTask,
    clearCompleted,
  };
});
