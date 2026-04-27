import { defineStore } from "pinia";
import { ref } from "vue";

export const useAuthStore = defineStore("auth", () => {
  const cookie = ref<string>(localStorage.getItem("fanqie_cookie") || "");
  const isCookieOpen = ref(false);

  const defaultDownloadDir = ref<string>(
    localStorage.getItem("download_dir") || "",
  );

  function saveCookie(newCookie: string) {
    const cleaned = newCookie.replace(/[\r\n]/g, "").trim();
    cookie.value = cleaned;
    localStorage.setItem("fanqie_cookie", cleaned);
  }

  function openCookie() {
    isCookieOpen.value = true;
  }

  function closeCookie() {
    isCookieOpen.value = false;
  }

  function saveDownloadDir(dir: string) {
    defaultDownloadDir.value = dir;
    localStorage.setItem("download_dir", dir);
  }

  return {
    cookie,
    isCookieOpen,
    defaultDownloadDir,
    saveCookie,
    openCookie,
    closeCookie,
    saveDownloadDir,
  };
});
