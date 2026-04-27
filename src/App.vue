<script setup lang="ts">
import { onMounted, ref, watch, computed } from "vue";
import { useLeaderboardStore } from "@/stores/leaderboard";
import { useBookStore } from "@/stores/book";
import { useAuthStore } from "@/stores/auth";
import { useDownloadStore } from "@/stores/download";
import LeaderboardSidebar from "@/components/LeaderboardSidebar.vue";
import BookList from "@/components/BookList.vue";
import BookDetailModal from "@/components/BookDetailModal.vue";
import ReaderModal from "@/components/ReaderModal.vue";
import CookieModal from "@/components/CookieModal.vue";
import DownloadPanel from "@/components/DownloadPanel.vue";
import ToastNotification from "@/components/ToastNotification.vue";

import type { Book, Chapter } from "@/types";
import ExportModal from "@/components/ExportModal.vue";

const leaderboardStore = useLeaderboardStore();
const bookStore = useBookStore();
const authStore = useAuthStore();
const downloadStore = useDownloadStore();

const toastMsg = ref("");
let toastTimer: ReturnType<typeof setTimeout> | null = null;
const showExportModal = ref(false);

const currentLeaderboardName = computed(() => {
  for (const group of leaderboardStore.leaderboards) {
    for (const item of group.items) {
      if (item.id === leaderboardStore.activeBoard) {
        return item.name;
      }
    }
  }
  return leaderboardStore.activeBoard;
});

function showToast(msg: string) {
  toastMsg.value = msg;
  if (toastTimer) clearTimeout(toastTimer);
  toastTimer = setTimeout(() => {
    toastMsg.value = "";
  }, 3000);
}

onMounted(() => {
  leaderboardStore.fetchLeaderboards();
});

watch(
  () => leaderboardStore.activeBoard,
  (newBoard) => {
    if (newBoard) {
      bookStore.fetchBooks(newBoard);
    }
  },
);

function handleExport() {
  showExportModal.value = true;
}

function handleOpenBook(book: Book) {
  bookStore.fetchBookDetail(book);
}

function handleDownload() {
  const selectedIds = Array.from(bookStore.selectedChapters);
  if (selectedIds.length === 0) {
    showToast("请至少选择一章进行下载");
    return;
  }

  const selectedChapters = bookStore.bookChapters.filter((c) =>
    selectedIds.includes(c.id),
  );

  const hasVipSelected = selectedChapters.some((c) => !c.is_free);
  if (hasVipSelected && !authStore.cookie) {
    authStore.openCookie();
    return;
  }

  downloadStore.addTask(
    bookStore.selectedBook?.title || "小说",
    selectedChapters,
    authStore.cookie,
    authStore.defaultDownloadDir,
  );

  downloadStore.isPanelOpen = true;
  showToast(`已添加下载任务：${selectedChapters.length} 章`);
}

function handleReadChapter(chapter: Chapter) {
  if (!chapter.is_free && !authStore.cookie) {
    authStore.openCookie();
    return;
  }
  bookStore.readChapter(chapter.id);
}
</script>

<template>
  <div
    class="w-full h-screen bg-slate-50 flex flex-col font-sans text-slate-800 overflow-hidden"
  >
    <header
      class="h-14 shrink-0 bg-white border-b border-slate-200 px-6 flex items-center justify-between"
    >
      <div class="flex items-center gap-3">
        <div
          class="w-9 h-9 bg-orange-500 rounded-lg flex items-center justify-center shadow-sm shadow-orange-200/50"
        >
          <div class="w-5 h-3 border-2 border-white rounded-sm"></div>
        </div>
        <h1 class="font-bold text-lg tracking-tight">
          番茄小说榜单提取
          <span class="text-orange-500">Pro</span>
        </h1>
      </div>
      <div class="flex items-center gap-3">
        <button
          @click="downloadStore.togglePanel()"
          class="relative px-3 py-1.5 bg-slate-100 text-slate-700 text-sm font-semibold rounded-md hover:bg-slate-200 transition-colors"
        >
          下载管理
          <span
            v-if="downloadStore.hasActiveTasks"
            class="absolute -top-1 -right-1 w-2.5 h-2.5 bg-orange-500 rounded-full animate-pulse"
          />
        </button>
        <button
          @click="authStore.openCookie()"
          class="px-3 py-1.5 bg-slate-900 text-white text-sm font-semibold rounded-md hover:bg-slate-800 transition-colors"
        >
          {{ authStore.cookie ? "Cookie 已配置" : "配置 Cookie" }}
        </button>
      </div>
    </header>

    <main class="flex-1 flex p-4 gap-4 overflow-hidden">
      <LeaderboardSidebar />
      <BookList
        :loading="bookStore.loadingBooks"
        :books="bookStore.books"
        @select-book="handleOpenBook"
        @export="handleExport"
      />
    </main>

    <footer
      class="h-8 bg-slate-900 text-[10px] flex items-center justify-between px-6 text-slate-500 uppercase tracking-widest shrink-0"
    >
      <div>
        Status:
        <span class="text-green-500">Engine Ready</span>
      </div>
      <div>tomato-rank-download v1.0.0 • Tauri Build</div>
    </footer>

    <BookDetailModal
      v-if="bookStore.selectedBook"
      :book="bookStore.selectedBook"
      :chapters="bookStore.bookChapters"
      :selected-chapters="bookStore.selectedChapters"
      :loading="bookStore.loadingDetail"
      @close="bookStore.closeBookDetail()"
      @toggle-chapter="bookStore.toggleChapterSelection($event)"
      @toggle-all="bookStore.toggleAllChapters()"
      @download="handleDownload"
      @read-chapter="handleReadChapter"
    />

    <ReaderModal
      v-if="bookStore.readerContent"
      :content="bookStore.readerContent"
      @close="bookStore.readerContent = null"
    />

    <ExportModal
      v-if="showExportModal"
      :total-books="bookStore.books.length"
      :books="bookStore.books"
      :leaderboard-id="leaderboardStore.activeBoard"
      :leaderboard-name="currentLeaderboardName"
      @close="showExportModal = false"
    />

    <CookieModal
      v-if="authStore.isCookieOpen"
      :cookie="authStore.cookie"
      @save="
        authStore.saveCookie($event);
        authStore.closeCookie();
        showToast('Cookie 已保存');
      "
      @close="authStore.closeCookie()"
    />

    <DownloadPanel />

    <ToastNotification :message="toastMsg" />
  </div>
</template>
