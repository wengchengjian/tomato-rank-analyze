<script setup lang="ts">
import { useLeaderboardStore } from "@/stores/leaderboard";
import { cn } from "@/utils/cn";

const store = useLeaderboardStore();
</script>

<template>
  <aside class="w-72 flex flex-col gap-3 shrink-0">
    <div
      class="bg-white p-4 rounded-xl border border-slate-200 shadow-sm flex flex-col gap-2"
    >
      <div class="flex justify-between items-center">
        <label class="block text-xs font-bold uppercase text-slate-400"
          >榜单分类</label
        >
        <button
          @click="store.clearCache()"
          class="text-xs text-orange-500 hover:text-orange-600 underline"
        >
          清空缓存
        </button>
      </div>
    </div>

    <div
      class="flex-1 bg-white rounded-xl border border-slate-200 shadow-sm flex flex-col overflow-hidden"
    >
      <div
        class="p-3 border-b border-slate-100 flex justify-between items-center bg-slate-50/50"
      >
        <h3 class="text-sm font-bold">排行榜</h3>
        <span
          class="text-[10px] bg-slate-200 px-2 py-0.5 rounded text-slate-600"
          >选择</span
        >
      </div>

      <div class="flex-1 overflow-y-auto w-full">
        <template v-if="store.loadingConfig">
          <div
            v-for="i in 4"
            :key="i"
            class="h-10 m-2 bg-slate-100 animate-pulse rounded-lg"
          />
        </template>
        <template v-else>
          <div
            v-for="group in store.leaderboards"
            :key="group.title"
            class="w-full"
          >
            <button
              @click="store.toggleGroup(group.title)"
              class="w-full text-left px-4 py-2.5 bg-slate-50/50 border-y border-slate-100 flex items-center justify-between font-bold text-slate-800 hover:bg-slate-100 transition-colors"
            >
              <span class="text-sm">{{ group.title }}</span>
              <svg
                :class="
                  cn(
                    'w-4 h-4 transition-transform duration-200 text-slate-400',
                    store.expandedGroups[group.title] ? 'rotate-180' : '',
                  )
                "
                fill="none"
                viewBox="0 0 24 24"
                stroke="currentColor"
              >
                <path
                  stroke-linecap="round"
                  stroke-linejoin="round"
                  stroke-width="2"
                  d="M19 9l-7 7-7-7"
                />
              </svg>
            </button>
            <div v-if="store.expandedGroups[group.title]" class="flex flex-col">
              <button
                v-for="board in group.items"
                :key="board.id"
                @click="store.activeBoard = board.id"
                :class="
                  cn(
                    'w-full text-left py-2 px-4 flex items-center gap-3 cursor-pointer transition-colors border-l-4',
                    store.activeBoard === board.id
                      ? 'bg-orange-50 border-orange-500 hover:bg-orange-50'
                      : 'border-transparent hover:bg-slate-50',
                  )
                "
              >
                <span
                  :class="
                    cn(
                      'text-sm',
                      store.activeBoard === board.id
                        ? 'font-bold text-slate-900'
                        : 'font-medium text-slate-600',
                    )
                  "
                >
                  {{ board.name }}
                </span>
              </button>
            </div>
          </div>
        </template>
      </div>
    </div>
  </aside>
</template>
