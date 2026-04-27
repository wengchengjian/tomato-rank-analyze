<script setup lang="ts">
import { ref } from "vue";
import { Cookie } from "lucide-vue-next";

const props = defineProps<{
  cookie: string;
}>();

const emit = defineEmits<{
  save: [cookie: string];
  close: [];
}>();

const tempCookie = ref(props.cookie);
</script>

<template>
  <div class="fixed inset-0 z-[70] flex items-center justify-center p-4">
    <div
      @click="emit('close')"
      class="absolute inset-0 bg-black/40 backdrop-blur-sm"
    />
    <div
      class="bg-white border border-slate-200 p-6 rounded-xl w-full max-w-lg relative z-10 shadow-xl"
    >
      <div
        class="w-10 h-10 bg-orange-600 border border-orange-700 text-white rounded-lg flex items-center justify-center mb-5 shadow-sm"
      >
        <Cookie class="w-5 h-5" />
      </div>
      <h3 class="text-lg font-black text-slate-900 tracking-tight mb-2">
        配置访问 Cookie
      </h3>
      <p class="text-slate-500 text-sm mb-5 leading-relaxed">
        提取 VIP 付费内容需要您在下方填入番茄小说网页端的有效
        Cookie。请在浏览器中登录
        <a
          href="https://fanqienovel.com"
          target="_blank"
          class="text-orange-600 underline"
          >fanqienovel.com</a
        >，打开开发者工具 (F12) → 网络 → 任意请求 → 复制 Cookie 请求头的值。
      </p>
      <div class="flex flex-col gap-2 mb-5">
        <label
          class="text-[10px] font-bold text-slate-400 uppercase tracking-widest"
        >
          Cookie 字符串
        </label>
        <textarea
          v-model="tempCookie"
          rows="5"
          placeholder="粘贴完整的 Cookie 字符串，如：ttwid=xxx; novel_web_id=xxx; ..."
          class="w-full bg-slate-50 border border-slate-200 focus:border-orange-500/50 focus:ring-4 focus:ring-orange-500/10 px-4 py-2.5 rounded-md text-sm outline-none transition-all placeholder:text-slate-400 text-slate-800 block resize-none font-mono text-xs leading-relaxed"
        />
      </div>
      <div class="flex gap-3">
        <button
          @click="emit('close')"
          class="flex-1 py-2 bg-white border border-slate-200 hover:bg-slate-50 text-slate-600 rounded-md text-sm font-bold shadow-sm transition-colors uppercase tracking-wider"
        >
          取消
        </button>
        <button
          @click="emit('save', tempCookie)"
          class="flex-1 py-2 bg-orange-600 hover:bg-orange-700 text-white rounded-md text-sm font-bold transition-colors shadow-sm uppercase tracking-wider"
        >
          保存配置
        </button>
      </div>
    </div>
  </div>
</template>
