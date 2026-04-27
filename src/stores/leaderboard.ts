import { defineStore } from "pinia";
import { ref } from "vue";
import type { LeaderboardGroup } from "@/types";

const CACHE_HOURS = 72;

function setCache(key: string, data: unknown, ttlHours?: number) {
  const item = {
    data,
    expiry: ttlHours ? Date.now() + ttlHours * 3600 * 1000 : null,
  };
  localStorage.setItem(key, JSON.stringify(item));
}

function getCache(key: string): unknown | null {
  const itemStr = localStorage.getItem(key);
  if (!itemStr) return null;
  const item = JSON.parse(itemStr);
  if (item.expiry && Date.now() > item.expiry) {
    localStorage.removeItem(key);
    return null;
  }
  return item.data;
}

export const useLeaderboardStore = defineStore("leaderboard", () => {
  const leaderboards = ref<LeaderboardGroup[]>([]);
  const activeBoard = ref<string>("");
  const expandedGroups = ref<Record<string, boolean>>({ 男频阅读榜: true });
  const loadingConfig = ref(true);

  async function fetchLeaderboards() {
    const cachedBoards = getCache("fanqie_boards");
    if (cachedBoards) {
      leaderboards.value = cachedBoards as LeaderboardGroup[];
      activeBoard.value =
        (cachedBoards as LeaderboardGroup[])[0]?.items[0]?.id || "";
      loadingConfig.value = false;
      return;
    }

    try {
      const { invoke } = await import("@tauri-apps/api/core");
      const result = await invoke<LeaderboardGroup[]>("fetch_leaderboards");

      leaderboards.value = result;
      activeBoard.value = result[0]?.items[0]?.id || "";
      setCache("fanqie_boards", result, CACHE_HOURS);
    } catch (e) {
      console.error("获取排行榜失败:", e);
    } finally {
      loadingConfig.value = false;
    }
  }

  function toggleGroup(title: string) {
    expandedGroups.value = {
      ...expandedGroups.value,
      [title]: !expandedGroups.value[title],
    };
  }

  function clearCache() {
    localStorage.clear();
    location.reload();
  }

  return {
    leaderboards,
    activeBoard,
    expandedGroups,
    loadingConfig,
    fetchLeaderboards,
    toggleGroup,
    clearCache,
  };
});
