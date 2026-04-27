import { defineStore } from "pinia";
import { ref } from "vue";
import type { Book, BookDetail, Chapter, ChapterContent } from "@/types";
import { useAuthStore } from "@/stores/auth";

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

function getCookie(): string {
  return useAuthStore().cookie;
}

export const useBookStore = defineStore("book", () => {
  const books = ref<Book[]>([]);
  const loadingBooks = ref(false);

  const selectedBook = ref<BookDetail | null>(null);
  const bookChapters = ref<Chapter[]>([]);
  const selectedChapters = ref<Set<string>>(new Set());
  const loadingDetail = ref(false);

  const readerContent = ref<ChapterContent | null>(null);

  async function fetchBooks(leaderboardId: string) {
    loadingBooks.value = true;
    const cachedBooks = getCache(`fanqie_books_${leaderboardId}`);
    if (cachedBooks) {
      books.value = cachedBooks as Book[];
      loadingBooks.value = false;
      return;
    }

    try {
      const { invoke } = await import("@tauri-apps/api/core");
      const result = await invoke<Book[]>("fetch_books", { leaderboardId });

      books.value = result;
      setCache(`fanqie_books_${leaderboardId}`, result, CACHE_HOURS);
    } catch (e) {
      console.error("获取书籍失败:", e);
    } finally {
      loadingBooks.value = false;
    }
  }

  async function fetchBookDetail(book: Book) {
    loadingDetail.value = true;
    try {
      const { invoke } = await import("@tauri-apps/api/core");

      const chapters = await invoke<Chapter[]>("fetch_chapters", {
        bookId: book.id,
        cookie: getCookie() || null,
      });

      const bookDetails: BookDetail = {
        id: book.id,
        title: book.title,
        author: book.author,
        synopsis: book.synopsis,
        cover: book.cover,
        chapters,
      };

      selectedBook.value = bookDetails;
      bookChapters.value = chapters;
      selectedChapters.value = new Set(chapters.map((c) => c.id));
    } catch (e) {
      console.error("获取书籍详情失败:", e);
    } finally {
      loadingDetail.value = false;
    }
  }

  async function readChapter(chapterId: string) {
    try {
      const { invoke } = await import("@tauri-apps/api/core");
      const result = await invoke<ChapterContent>("read_chapter", {
        chapterId,
        cookie: getCookie() || null,
      });
      readerContent.value = result;
    } catch (e) {
      console.error("阅读章节失败:", e);
      readerContent.value = {
        title: "加载失败",
        content: "无法获取章节内容，可能是反爬限制。",
      };
    }
  }

  function toggleChapterSelection(cid: string) {
    const next = new Set(selectedChapters.value);
    if (next.has(cid)) next.delete(cid);
    else next.add(cid);
    selectedChapters.value = next;
  }

  function toggleAllChapters() {
    if (selectedChapters.value.size === bookChapters.value.length) {
      selectedChapters.value = new Set();
    } else {
      selectedChapters.value = new Set(bookChapters.value.map((c) => c.id));
    }
  }

  function closeBookDetail() {
    selectedBook.value = null;
    bookChapters.value = [];
    selectedChapters.value = new Set();
  }

  return {
    books,
    loadingBooks,
    selectedBook,
    bookChapters,
    selectedChapters,
    loadingDetail,
    readerContent,
    fetchBooks,
    fetchBookDetail,
    readChapter,
    toggleChapterSelection,
    toggleAllChapters,
    closeBookDetail,
  };
});
