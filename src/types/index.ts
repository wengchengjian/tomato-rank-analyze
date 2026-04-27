export interface LeaderboardItem {
  id: string;
  name: string;
}

export interface LeaderboardGroup {
  title: string;
  items: LeaderboardItem[];
}

export interface Book {
  id: string;
  rank: number;
  title: string;
  author: string;
  synopsis: string;
  cover: string;
  summary?: string;
}

export interface Chapter {
  id: string;
  index: number;
  title: string;
  is_free: boolean;
}

export interface BookDetail {
  id: string;
  title: string;
  author: string;
  synopsis: string;
  cover: string;
  chapters: Chapter[];
}

export interface ChapterContent {
  title: string;
  content: string;
}

export interface DownloadTask {
  id: string;
  bookTitle: string;
  totalChapters: number;
  completedChapters: number;
  status: "pending" | "downloading" | "completed" | "error";
  errorMessage?: string;
}
