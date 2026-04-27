<script setup lang="ts">
import type { Book } from "@/types";

defineProps<{
  loading: boolean;
  books: Book[];
}>();

const emit = defineEmits<{
  "select-book": [book: Book];
  export: [];
}>();

function onCoverError(e: Event) {
  (e.target as HTMLElement)?.remove();
}
</script>

<template>
  <div class="flex-1 flex flex-col gap-3 overflow-y-auto pr-1 pb-4">
    <div
      class="bg-white p-3 rounded-xl border border-slate-200 shadow-sm flex items-center justify-between"
    >
      <h2 class="font-bold text-slate-800 text-sm">当前榜单详情</h2>
      <button
        @click="emit('export')"
        :disabled="books.length === 0"
        class="px-3 py-1.5 bg-orange-500 hover:bg-orange-600 disabled:bg-slate-300 disabled:cursor-not-allowed text-white text-xs font-bold rounded-lg shadow-sm transition-colors"
      >
        导出榜单及套路总结 (CSV)
      </button>
    </div>

    <template v-if="loading">
      <div class="flex flex-col gap-3">
        <div
          v-for="i in 6"
          :key="i"
          class="flex gap-3 p-3 rounded-xl border border-slate-200 bg-white shadow-sm animate-pulse"
        >
          <div class="w-20 h-28 bg-slate-200 rounded-lg shrink-0" />
          <div class="flex-1 py-1">
            <div class="h-4 bg-slate-200 rounded w-3/4 mb-2" />
            <div class="h-3 bg-slate-200 rounded w-1/2 mb-3" />
            <div class="h-3 bg-slate-100 rounded w-full" />
          </div>
        </div>
      </div>
    </template>
    <template v-else>
      <div class="flex flex-col gap-3">
        <div
          v-for="book in books"
          :key="book.id"
          @click="emit('select-book', book)"
          class="bg-white rounded-xl border border-slate-200 shadow-sm flex overflow-hidden hover:border-orange-300 hover:shadow-md cursor-pointer transition-all"
        >
          <div class="p-3 flex gap-3 w-full">
            <img
              v-if="book.cover"
              :src="book.cover"
              :alt="book.title"
              @error="onCoverError"
              class="w-20 h-28 object-cover rounded-md shadow-inner shrink-0 bg-slate-200"
            />
            <div
              v-else
              class="w-20 h-28 rounded-md shadow-inner shrink-0 bg-slate-200"
            />
            <div class="flex-1 py-1 min-w-0">
              <div class="flex justify-between items-start mb-1">
                <h2
                  class="text-base font-black text-slate-900 truncate"
                  :title="book.title"
                >
                  {{ book.title }}
                </h2>
                <span
                  class="px-1.5 py-0.5 bg-green-100 text-green-700 text-[10px] font-bold rounded uppercase shrink-0 ml-2"
                >
                  TOP {{ book.rank }}
                </span>
              </div>
              <p
                class="text-xs text-slate-600 leading-relaxed line-clamp-2 mt-1"
              >
                {{ book.synopsis }}
              </p>
              <div
                v-if="book.summary"
                class="mt-1 text-xs text-orange-600 font-medium bg-orange-50 px-2 py-0.5 rounded inline-block"
              >
                {{ book.summary }}
              </div>
              <div class="mt-2 flex gap-4">
                <div class="flex flex-col">
                  <span class="text-[10px] text-slate-400 uppercase font-bold"
                    >作者</span
                  >
                  <span class="text-xs font-bold text-slate-700">{{
                    book.author
                  }}</span>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </template>
  </div>
</template>
