<script setup lang="ts">
import { ref } from "vue";
import type { BookDetail, Chapter } from "@/types";
import { cn } from "@/utils/cn";
import { X, BookOpen, FileDown, ShieldAlert } from "lucide-vue-next";
import { useAuthStore } from "@/stores/auth";

defineProps<{
  book: BookDetail;
  chapters: Chapter[];
  selectedChapters: Set<string>;
  loading: boolean;
}>();

const emit = defineEmits<{
  close: [];
  "toggle-chapter": [cid: string];
  "toggle-all": [];
  download: [];
  "read-chapter": [chapter: Chapter];
}>();

const authStore = useAuthStore();
const tab = ref<"chapters" | "download">("chapters");

function onCoverError(e: Event) {
  (e.target as HTMLElement)?.remove();
}
</script>

<template>
  <div class="fixed inset-0 z-40 flex items-center justify-center p-4">
    <div
      @click="emit('close')"
      class="absolute inset-0 bg-black/40 backdrop-blur-sm"
    />
    <div
      class="relative bg-white w-full max-w-4xl max-h-[90vh] rounded-xl shadow-2xl overflow-hidden flex flex-col z-50 border border-slate-200"
    >
      <div
        class="p-5 border-b border-slate-100 flex gap-5 shrink-0 bg-white relative"
      >
        <button
          @click="emit('close')"
          class="absolute top-3 right-3 p-2 rounded-md hover:bg-slate-100 text-slate-400 transition-colors"
        >
          <X class="w-5 h-5" />
        </button>

        <div
          class="w-28 h-40 bg-slate-200 rounded-md shadow-inner shrink-0 relative overflow-hidden border border-slate-100 flex items-center justify-center"
        >
          <img
            v-if="book.cover"
            :src="book.cover"
            :alt="book.title"
            @error="onCoverError"
            class="w-full h-full object-cover"
          />
        </div>

        <div class="flex-1 py-1 flex flex-col justify-between">
          <div>
            <div class="flex justify-between items-start pr-8">
              <h2 class="text-xl font-black text-slate-900 leading-tight">
                {{ book.title }}
              </h2>
            </div>
            <p class="text-sm text-slate-600 mt-2 line-clamp-3 leading-relaxed">
              简介：{{ book.synopsis }}
            </p>
          </div>
          <div class="mt-3 flex gap-3">
            <button
              @click="tab = 'chapters'"
              class="bg-slate-900 text-white px-4 py-2 rounded-md text-sm font-semibold hover:bg-slate-800 transition-colors flex items-center gap-2"
            >
              <BookOpen class="w-4 h-4" />
              目录与阅读
            </button>
            <button
              @click="tab = 'download'"
              class="bg-orange-600 text-white px-4 py-2 rounded-md text-sm font-semibold shadow-sm shadow-orange-200 hover:bg-orange-700 transition-colors flex items-center gap-2"
            >
              <FileDown class="w-4 h-4" />
              提取与下载
            </button>
          </div>
        </div>
      </div>

      <div class="flex px-5 border-b border-slate-100 shrink-0 bg-slate-50/50">
        <button
          v-for="t in ['chapters', 'download'] as const"
          :key="t"
          @click="tab = t"
          :class="
            cn(
              'py-3 px-5 text-sm font-bold border-b-2 transition-colors relative -mb-[1px]',
              tab === t
                ? 'border-orange-500 text-orange-600'
                : 'border-transparent text-slate-500 hover:text-slate-700 hover:bg-slate-100/50',
            )
          "
        >
          {{ t === "chapters" ? "章节预览" : "提取与下载" }}
        </button>
      </div>

      <div class="flex-1 overflow-y-auto p-5 bg-slate-50/30">
        <div v-if="loading" class="flex items-center justify-center py-12">
          <span
            class="w-8 h-8 border-3 border-slate-200 border-t-orange-500 rounded-full animate-spin"
          />
        </div>

        <template v-else>
          <div v-if="tab === 'chapters'" class="flex flex-col gap-3">
            <h4
              class="text-xs font-bold text-slate-400 uppercase tracking-widest px-1"
            >
              章节列表 (点击阅读免费内容)
            </h4>
            <div class="space-y-2">
              <div
                v-for="chap in chapters"
                :key="chap.id"
                @click="emit('read-chapter', chap)"
                :class="
                  cn(
                    'relative bg-white p-3 rounded-lg border transition-all cursor-pointer',
                    chap.is_free
                      ? 'border-slate-100 hover:border-orange-300'
                      : 'border-slate-100 opacity-50 select-none',
                  )
                "
              >
                <div
                  v-if="!chap.is_free"
                  class="absolute inset-0 bg-slate-900/5 backdrop-blur-[1px] flex items-center justify-center rounded-lg pointer-events-none"
                >
                  <span
                    class="text-[10px] bg-slate-800 text-white px-2 py-1 rounded font-bold"
                  >
                    VIP章节 - 需配置Cookie
                  </span>
                </div>
                <p
                  :class="
                    cn(
                      'text-xs font-bold mb-0.5',
                      chap.is_free ? 'text-orange-600' : 'text-slate-400',
                    )
                  "
                >
                  {{ chap.title }}
                </p>
                <p
                  :class="
                    cn(
                      'text-xs',
                      chap.is_free ? 'text-slate-500 italic' : 'text-slate-300',
                    )
                  "
                >
                  {{
                    chap.is_free
                      ? "点击阅读免费内容..."
                      : "[锁定内容，无法预览]"
                  }}
                </p>
              </div>
            </div>
          </div>

          <div v-else class="flex flex-col h-full gap-3">
            <div
              class="bg-white border border-slate-200 rounded-xl shadow-sm p-3 flex items-center justify-between shrink-0"
            >
              <div class="flex flex-col">
                <div
                  class="flex items-center gap-2 mb-1 cursor-pointer"
                  @click="emit('toggle-all')"
                >
                  <input
                    type="checkbox"
                    :checked="selectedChapters.size === chapters.length"
                    readonly
                    class="w-4 h-4 rounded border-slate-300 text-orange-600 focus:ring-orange-500 accent-orange-600"
                  />
                  <label class="text-sm font-bold cursor-pointer">
                    全选所有章节 (共 {{ chapters.length }} 章)
                  </label>
                </div>
                <p class="text-[11px] text-slate-400 italic font-medium mt-0.5">
                  * VIP章节将使用已配置的 Cookie 进行提取
                </p>
              </div>
              <button
                @click="emit('download')"
                class="px-6 py-2.5 bg-orange-600 text-white font-black rounded-lg shadow-lg shadow-orange-200 hover:scale-[1.02] active:scale-[0.98] transition-all"
              >
                添加到下载队列
              </button>
            </div>

            <div
              v-if="!authStore.cookie"
              class="bg-slate-100 text-slate-600 p-3 rounded-xl flex gap-2 text-xs font-bold border border-slate-200"
            >
              <ShieldAlert class="w-4 h-4 shrink-0 text-amber-500" />
              <p>提醒：未配置 Cookie，提取 VIP 章节将得到防盗提示文本。</p>
            </div>

            <div
              class="bg-white border border-slate-200 rounded-lg overflow-hidden flex flex-col"
            >
              <div
                v-for="chap in chapters"
                :key="chap.id"
                @click="emit('toggle-chapter', chap.id)"
                class="flex items-center gap-3 p-2.5 cursor-pointer select-none border-b border-slate-100 last:border-b-0 transition-colors hover:bg-slate-50"
              >
                <input
                  type="checkbox"
                  :checked="selectedChapters.has(chap.id)"
                  readonly
                  class="w-4 h-4 rounded border-slate-300 text-orange-600 focus:ring-orange-500/50 pointer-events-none accent-orange-500"
                />
                <span
                  :class="
                    cn(
                      'text-sm font-bold flex-1',
                      selectedChapters.has(chap.id)
                        ? 'text-slate-900'
                        : 'text-slate-600',
                    )
                  "
                >
                  {{ chap.title }}
                </span>
                <span
                  v-if="!chap.is_free"
                  class="text-[10px] bg-slate-100 text-slate-500 px-2 py-0.5 rounded font-bold uppercase tracking-wider"
                >
                  VIP
                </span>
              </div>
            </div>
          </div>
        </template>
      </div>
    </div>
  </div>
</template>
