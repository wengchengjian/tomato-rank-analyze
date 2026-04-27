<script setup lang="ts">
import { useDownloadStore } from "@/stores/download";
import {
  X,
  Trash2,
  FolderOpen,
  CheckCircle,
  AlertCircle,
  Loader2,
} from "lucide-vue-next";
import { useAuthStore } from "@/stores/auth";

const downloadStore = useDownloadStore();
const authStore = useAuthStore();

async function selectDownloadDir() {
  const { open } = await import("@tauri-apps/plugin-dialog");
  const selected = await open({
    directory: true,
    multiple: false,
    title: "选择下载目录",
  });
  if (selected && typeof selected === "string") {
    authStore.saveDownloadDir(selected);
  }
}

function getProgressPercent(task: {
  completedChapters: number;
  totalChapters: number;
}) {
  if (task.totalChapters === 0) return 0;
  return Math.round((task.completedChapters / task.totalChapters) * 100);
}
</script>

<template>
  <div
    class="fixed right-0 top-14 bottom-8 w-96 bg-white border-l border-slate-200 shadow-xl z-30 flex flex-col transition-transform duration-300"
    :class="downloadStore.isPanelOpen ? 'translate-x-0' : 'translate-x-full'"
  >
    <div
      class="p-4 border-b border-slate-100 flex items-center justify-between shrink-0 bg-slate-50/50"
    >
      <h3 class="font-bold text-sm text-slate-800">下载管理</h3>
      <div class="flex items-center gap-2">
        <button
          v-if="
            downloadStore.tasks.some(
              (t) => t.status === 'completed' || t.status === 'error',
            )
          "
          @click="downloadStore.clearCompleted()"
          class="text-xs text-slate-400 hover:text-slate-600 transition-colors"
        >
          清除已完成
        </button>
        <button
          @click="downloadStore.togglePanel()"
          class="p-1 rounded hover:bg-slate-100 text-slate-400 transition-colors"
        >
          <X class="w-4 h-4" />
        </button>
      </div>
    </div>

    <div class="p-4 border-b border-slate-100 shrink-0">
      <div class="flex items-center gap-2">
        <FolderOpen class="w-4 h-4 text-slate-400 shrink-0" />
        <span class="text-xs text-slate-500 flex-1 truncate">
          {{ authStore.defaultDownloadDir || "未设置（每次手动选择）" }}
        </span>
        <button
          @click="selectDownloadDir()"
          class="text-xs text-orange-600 hover:text-orange-700 font-bold shrink-0"
        >
          更改
        </button>
      </div>
    </div>

    <div class="flex-1 overflow-y-auto p-4">
      <div
        v-if="downloadStore.tasks.length === 0"
        class="flex flex-col items-center justify-center h-full text-slate-300"
      >
        <FolderOpen class="w-12 h-12 mb-3" />
        <p class="text-sm font-medium">暂无下载任务</p>
      </div>

      <div v-else class="flex flex-col gap-3">
        <div
          v-for="task in downloadStore.tasks"
          :key="task.id"
          class="bg-slate-50 border border-slate-200 rounded-lg p-3"
        >
          <div class="flex items-start justify-between mb-2">
            <div class="flex-1 min-w-0">
              <h4 class="text-sm font-bold text-slate-800 truncate">
                {{ task.bookTitle }}
              </h4>
              <p class="text-[11px] text-slate-400 mt-0.5">
                {{ task.completedChapters }} / {{ task.totalChapters }} 章
                <span
                  v-if="task.status === 'downloading'"
                  class="text-orange-500"
                >
                  · {{ getProgressPercent(task) }}%
                </span>
              </p>
            </div>
            <div class="flex items-center gap-1 shrink-0 ml-2">
              <Loader2
                v-if="task.status === 'downloading'"
                class="w-4 h-4 text-orange-500 animate-spin"
              />
              <CheckCircle
                v-else-if="task.status === 'completed'"
                class="w-4 h-4 text-green-500"
              />
              <AlertCircle
                v-else-if="task.status === 'error'"
                class="w-4 h-4 text-red-500"
              />
              <button
                @click="downloadStore.removeTask(task.id)"
                class="p-1 rounded hover:bg-slate-200 text-slate-300 hover:text-red-500 transition-colors"
              >
                <Trash2 class="w-3.5 h-3.5" />
              </button>
            </div>
          </div>

          <div class="w-full bg-slate-200 rounded-full h-1.5 overflow-hidden">
            <div
              class="h-full rounded-full transition-all duration-300"
              :class="{
                'bg-orange-500': task.status === 'downloading',
                'bg-green-500': task.status === 'completed',
                'bg-red-400': task.status === 'error',
              }"
              :style="{ width: getProgressPercent(task) + '%' }"
            />
          </div>

          <p
            v-if="task.status === 'error' && task.errorMessage"
            class="text-[11px] text-red-500 mt-1.5"
          >
            {{ task.errorMessage }}
          </p>
        </div>
      </div>
    </div>
  </div>
</template>
