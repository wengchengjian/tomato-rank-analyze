<script setup lang="ts">
import { X } from "lucide-vue-next";

defineProps<{
  content: { title: string; content: string };
}>();

const emit = defineEmits<{
  close: [];
}>();
</script>

<template>
  <div
    class="fixed inset-0 z-[60] flex items-center justify-center p-4 bg-black/60 backdrop-blur-sm"
  >
    <div
      class="bg-white border border-slate-200 w-full max-w-2xl max-h-[85vh] rounded-xl shadow-xl flex flex-col overflow-hidden"
    >
      <div
        class="flex items-center justify-between p-4 border-b border-slate-100 shrink-0 bg-slate-50/50"
      >
        <h3 class="font-bold text-slate-800 text-sm truncate pr-4">
          {{ content.title }}
        </h3>
        <button
          @click="emit('close')"
          class="p-1.5 bg-white border border-slate-200 rounded-md text-slate-400 hover:text-slate-600 hover:bg-slate-50 transition-colors"
        >
          <X class="w-4 h-4" />
        </button>
      </div>
      <div
        class="p-8 overflow-y-auto w-full max-w-[600px] mx-auto text-slate-700 text-sm leading-[2] whitespace-pre-wrap selection:bg-orange-200"
      >
        {{ content.content }}
      </div>
    </div>
  </div>
</template>
