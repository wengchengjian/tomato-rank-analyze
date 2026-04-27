<script setup lang="ts">
import type { Book } from "@/types";
import { ref, computed, watch, onUnmounted } from "vue";
import {
  X,
  FileDown,
  AlertTriangle,
  CheckCircle,
  FileText,
  ExternalLink,
  Loader2,
  Settings2,
  ArrowRight,
  ChevronDown,
  ChevronUp,
  RotateCcw,
} from "lucide-vue-next";
import { useAuthStore } from "@/stores/auth";

const props = defineProps<{
  totalBooks: number;
  books: Book[];
  leaderboardId: string;
  leaderboardName: string;
}>();

const emit = defineEmits<{
  close: [];
}>();

const topN = ref(Math.min(10, props.totalBooks));
const chaptersToAnalyze = ref(3);

const topNError = ref("");
const chaptersError = ref("");

const showPromptConfig = ref(false);

const DEFAULT_SYSTEM_PROMPT = `你是一位资深网文编辑，擅长从开篇章节、金手指设计和核心卖点分析小说。现在需要你对批量提供的小说进行结构化总结。

【输出要求】
- 只输出一个合法的 JSON 数组，不要输出任何其他文字、注释或解释。
- 数组中的每个元素是一个对象，必须包含且仅包含两个 key："title", "summary"。
- 保持输入提供的小说顺序和数量，不得增减。
- "title"：小说标题（字符串）。
- "summary"：对该小说的开篇套路总结，必须包含「核心卖点」「金手指设计」「开篇章节拆解」「整体节奏与钩子」四个子部分，整体不要超过2000字。请用自然段落书写，不要使用 Markdown 标题符号，直接分四段即可。

【summary 各子部分要求】
1. 核心卖点：小说最独特的看点、目标读者、情绪爽点。
2. 金手指设计：来源、核心功能、限制或成长阶梯。
3. 开篇章节拆解：根据用户实际提供的正文章节（可能不止三章），逐章描述每一章的核心作用。每章需说明：如何建立代入感、结尾钩子是什么、金手指在该章是否登场或有何进展。
4. 整体节奏与钩子：开篇章节整体的情绪起伏、钩子递进关系、留给读者的长期追读动力。

【特别注意】
- 仔细阅读用户提供的小说正文内容，基于实际提供的章节数进行分析，不要假设固定为三章。例如用户只提供第一章，则只分析第一章；提供五章则分析五章。
- 如果某部小说只提供了元数据（如标题、简介、无正文），则 summary 中仅根据简介推断，并在开篇拆解部分注明"无正文"。
- JSON 中所有字符串必须使用双引号，内部双引号需要转义（\\"），换行符需转义为 \\n。`;

const DEFAULT_USER_PROMPT_TEMPLATE = `请分析以下批量小说，按照 system prompt 的要求输出 JSON 数组。
以下提供{book_count}部小说的元数据及前{chapters}章正文片段：
---
{book_descriptions}`;

const systemPrompt = ref(DEFAULT_SYSTEM_PROMPT);
const userPromptTemplate = ref(DEFAULT_USER_PROMPT_TEMPLATE);

type ModalState = "config" | "progress" | "success" | "error";
const state = ref<ModalState>("config");
const progressValue = ref(0);
const progressMessage = ref("");
const errorMessage = ref("");
const savedFilePath = ref("");
const auth = useAuthStore();
let backendCompleted = 0;
let backendTotal = 0;
let backendDone = false;
let progressTimer: ReturnType<typeof setInterval> | null = null;
let unlistenExport: (() => void) | null = null;
let isRunning = false;
let aiPhaseStart = 0;

function validateTopN(): boolean {
  const val = topN.value;
  if (!Number.isInteger(val) || val < 1) {
    topNError.value = "请输入至少 1 本";
    return false;
  }
  if (val > props.totalBooks) {
    topNError.value = `榜单最多 ${props.totalBooks} 本`;
    return false;
  }
  topNError.value = "";
  return true;
}

function validateChapters(): boolean {
  const val = chaptersToAnalyze.value;
  if (!Number.isInteger(val) || val < 0) {
    chaptersError.value = "请输入非负整数";
    return false;
  }
  if (val > 20) {
    chaptersError.value = "建议不超过 20 章";
    return false;
  }
  chaptersError.value = "";
  return true;
}

function formatTimestamp(): string {
  const d = new Date();
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}${pad(d.getMonth() + 1)}${pad(d.getDate())}_${pad(d.getHours())}${pad(d.getMinutes())}${pad(d.getSeconds())}`;
}

watch(topN, () => {
  if (state.value === "config") validateTopN();
});
watch(chaptersToAnalyze, () => {
  if (state.value === "config") validateChapters();
});

const tokenEstimate = computed(() => {
  const n = Math.max(1, topN.value || 1);
  const c = Math.max(0, chaptersToAnalyze.value || 0);
  const perBookInput = 50 + c * 2500;
  const perBookOutput = 800;
  const systemP = 800;
  return (systemP + n * (perBookInput + perBookOutput)) * 1.5;
});

const costEstimate = computed(() => {
  const tokens = tokenEstimate.value;
  return (tokens / 1_000_000) * 2;
});

const timeEstimate = computed(() => {
  const n = Math.max(1, topN.value || 1);
  const c = Math.max(0, chaptersToAnalyze.value || 0);
  const parallelFactor = Math.min(n, 3);
  const fetchTime = (n * (0.8 + c * 1.2)) / parallelFactor;
  const aiTime = n * 0.15;
  const totalSeconds = fetchTime + aiTime > 0 ? fetchTime + aiTime : 1;
  if (totalSeconds < 60) return `约 ${Math.round(totalSeconds)} 秒`;
  return `约 ${Math.floor(totalSeconds / 60)} 分 ${Math.round(totalSeconds % 60)} 秒`;
});

const canStart = computed(() => {
  return !topNError.value && !chaptersError.value && topN.value >= 1;
});

async function startExport() {
  if (isRunning) return;
  if (!validateTopN() || !validateChapters()) return;

  isRunning = true;
  state.value = "progress";
  progressValue.value = 0;
  progressMessage.value = "准备导出...";
  backendCompleted = 0;
  backendTotal = 0;
  backendDone = false;

  try {
    const { save } = await import("@tauri-apps/plugin-dialog");
    const { invoke } = await import("@tauri-apps/api/core");
    const { listen } = await import("@tauri-apps/api/event");

    const filePath = await save({
      defaultPath: `${props.leaderboardName}_${formatTimestamp()}.csv`,
      filters: [{ name: "CSV", extensions: ["csv"] }],
    });

    if (!filePath) {
      state.value = "config";
      isRunning = false;
      return;
    }

    unlistenExport = await listen<{
      completed: number;
      total: number;
      message: string;
    }>("export-progress", (event) => {
      const { completed, total, message } = event.payload;
      backendCompleted = completed;
      backendTotal = total;
      progressMessage.value = message;
      if (completed >= total && aiPhaseStart === 0) {
        aiPhaseStart = Date.now();
      }
    });

    progressTimer = setInterval(() => {
      if (backendDone) {
        if (progressValue.value < 90) {
          progressValue.value = Math.min(progressValue.value + 2, 90);
        }
        return;
      }

      if (backendTotal > 0 && backendCompleted >= backendTotal) {
        const elapsed = (Date.now() - aiPhaseStart) / 1000;
        const estAiTime = topN.value * 10;
        const aiPct = estAiTime > 0 ? (elapsed / estAiTime) * 40 : 0;
        progressValue.value = Math.max(50, Math.min(50 + aiPct, 90));
        return;
      }

      if (backendTotal > 0 && backendCompleted > 0) {
        const backendPct = (backendCompleted / backendTotal) * 50;
        progressValue.value = Math.max(
          progressValue.value,
          Math.min(backendPct, 50),
        );
      }

      if (progressValue.value < 5) {
        progressValue.value = Math.min(progressValue.value + 0.5, 5);
      }
    }, 300);

    await invoke("export_csv", {
      books: props.books,
      leaderboardId: props.leaderboardId,
      savePath: filePath,
      topN: topN.value,
      chaptersToAnalyze: chaptersToAnalyze.value,
      cookie: auth.cookie,
      systemPrompt:
        systemPrompt.value === DEFAULT_SYSTEM_PROMPT
          ? null
          : systemPrompt.value,
      userPromptTemplate:
        userPromptTemplate.value === DEFAULT_USER_PROMPT_TEMPLATE
          ? null
          : userPromptTemplate.value,
    });

    backendDone = true;
    savedFilePath.value = filePath;

    if (progressTimer) {
      clearInterval(progressTimer);
      progressTimer = null;
    }

    progressValue.value = 100;
    progressMessage.value = "导出完成！";
    setTimeout(() => {
      state.value = "success";
    }, 500);
  } catch (e) {
    if (progressTimer) {
      clearInterval(progressTimer);
      progressTimer = null;
    }
    backendDone = true;
    errorMessage.value = e instanceof Error ? e.message : String(e);
    progressValue.value = 0;
    state.value = "error";
  } finally {
    isRunning = false;
    if (unlistenExport) {
      unlistenExport();
      unlistenExport = null;
    }
  }
}

async function openFile() {
  if (!savedFilePath.value) return;
  try {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("open_file", { path: savedFilePath.value });
  } catch (e) {
    console.error("打开文件失败:", e);
  }
}

function resetForm() {
  state.value = "config";
  progressValue.value = 0;
  progressMessage.value = "";
  errorMessage.value = "";
  backendCompleted = 0;
  backendTotal = 0;
  backendDone = false;
}

function resetPrompts() {
  systemPrompt.value = DEFAULT_SYSTEM_PROMPT;
  userPromptTemplate.value = DEFAULT_USER_PROMPT_TEMPLATE;
}

onUnmounted(() => {
  if (progressTimer) clearInterval(progressTimer);
  if (unlistenExport) unlistenExport();
});
</script>

<template>
  <div class="fixed inset-0 z-[70] flex items-center justify-center p-4">
    <div
      @click="emit('close')"
      class="absolute inset-0 bg-black/40 backdrop-blur-sm"
    />
    <div
      class="relative bg-white w-full max-w-lg rounded-xl shadow-2xl overflow-hidden border border-slate-200 z-10"
    >
      <!-- Config State -->
      <template v-if="state === 'config'">
        <div
          class="p-6 border-b border-slate-100 flex items-center justify-between"
        >
          <div class="flex items-center gap-3">
            <div
              class="w-10 h-10 bg-orange-500 rounded-lg flex items-center justify-center shadow-sm shadow-orange-200/50"
            >
              <FileDown class="w-5 h-5 text-white" />
            </div>
            <div>
              <h3 class="text-lg font-black text-slate-900 leading-tight">
                导出及AI分析设置
              </h3>
              <p class="text-xs text-slate-400 font-medium">
                榜单共 {{ totalBooks }} 本书
              </p>
            </div>
          </div>
          <button
            @click="emit('close')"
            class="p-2 rounded-md hover:bg-slate-100 text-slate-400 transition-colors"
          >
            <X class="w-5 h-5" />
          </button>
        </div>

        <div class="p-6 space-y-5">
          <div class="flex gap-4">
            <div class="flex-1">
              <label
                class="text-[10px] font-bold text-slate-400 uppercase tracking-widest block mb-1.5"
              >
                分析前 N 本小说
              </label>
              <input
                v-model.number="topN"
                type="number"
                min="1"
                :max="totalBooks"
                class="w-full bg-slate-50 border border-slate-200 focus:border-orange-500/50 focus:ring-4 focus:ring-orange-500/10 px-3 py-2 rounded-md text-sm outline-none transition-all text-slate-800"
                :class="
                  topNError
                    ? 'border-red-400 focus:border-red-500 focus:ring-red-500/10'
                    : ''
                "
              />
              <p
                v-if="topNError"
                class="text-[11px] text-red-500 mt-1 font-medium"
              >
                {{ topNError }}
              </p>
            </div>
            <div class="flex-1">
              <label
                class="text-[10px] font-bold text-slate-400 uppercase tracking-widest block mb-1.5"
              >
                每本分析章节数
              </label>
              <input
                v-model.number="chaptersToAnalyze"
                type="number"
                min="0"
                max="20"
                class="w-full bg-slate-50 border border-slate-200 focus:border-orange-500/50 focus:ring-4 focus:ring-orange-500/10 px-3 py-2 rounded-md text-sm outline-none transition-all text-slate-800"
                :class="
                  chaptersError
                    ? 'border-red-400 focus:border-red-500 focus:ring-red-500/10'
                    : ''
                "
              />
              <p
                v-if="chaptersError"
                class="text-[11px] text-red-500 mt-1 font-medium"
              >
                {{ chaptersError }}
              </p>
            </div>
          </div>

          <div class="bg-amber-50 border border-amber-200 rounded-lg p-3.5">
            <div class="flex gap-2.5">
              <AlertTriangle class="w-5 h-5 text-amber-500 shrink-0 mt-0.5" />
              <div class="space-y-1.5">
                <p class="text-xs font-bold text-amber-800">使用提醒</p>
                <ul
                  class="text-[11px] text-amber-700 space-y-1 list-disc list-inside leading-relaxed"
                >
                  <li>分析过程会从番茄小说官网抓取章节内容，请确保网络连通</li>
                  <li>
                    AI 套路总结需要调用 OpenAI 兼容 API，将产生 Token 消耗
                  </li>
                  <li>处理时间取决于选择的小说数量和章节数</li>
                </ul>
              </div>
            </div>
          </div>

          <div class="border border-slate-200 rounded-lg overflow-hidden">
            <button
              @click="showPromptConfig = !showPromptConfig"
              class="w-full flex items-center justify-between px-3.5 py-2.5 bg-slate-50 hover:bg-slate-100 transition-colors"
            >
              <div class="flex items-center gap-2">
                <Settings2 class="w-4 h-4 text-slate-500" />
                <span class="text-xs font-bold text-slate-600"
                  >自定义提示词</span
                >
                <span class="text-[10px] text-slate-400"
                  >（可选，留空使用默认）</span
                >
              </div>
              <component
                :is="showPromptConfig ? ChevronUp : ChevronDown"
                class="w-4 h-4 text-slate-400"
              />
            </button>
            <div v-if="showPromptConfig" class="p-3.5 space-y-3 bg-white">
              <div>
                <div class="flex items-center justify-between mb-1.5">
                  <label
                    class="text-[10px] font-bold text-slate-500 uppercase tracking-widest"
                  >
                    System Prompt
                  </label>
                  <button
                    @click="systemPrompt = DEFAULT_SYSTEM_PROMPT"
                    class="flex items-center gap-1 text-[10px] text-slate-400 hover:text-orange-500 transition-colors"
                  >
                    <RotateCcw class="w-3 h-3" />
                    重置
                  </button>
                </div>
                <textarea
                  v-model="systemPrompt"
                  rows="6"
                  class="w-full bg-slate-50 border border-slate-200 focus:border-orange-500/50 focus:ring-4 focus:ring-orange-500/10 px-3 py-2 rounded-md text-xs outline-none transition-all text-slate-700 font-mono leading-relaxed resize-y"
                />
              </div>
              <div>
                <div class="flex items-center justify-between mb-1.5">
                  <label
                    class="text-[10px] font-bold text-slate-500 uppercase tracking-widest"
                  >
                    User Prompt 模板
                  </label>
                  <button
                    @click="userPromptTemplate = DEFAULT_USER_PROMPT_TEMPLATE"
                    class="flex items-center gap-1 text-[10px] text-slate-400 hover:text-orange-500 transition-colors"
                  >
                    <RotateCcw class="w-3 h-3" />
                    重置
                  </button>
                </div>
                <textarea
                  v-model="userPromptTemplate"
                  rows="4"
                  class="w-full bg-slate-50 border border-slate-200 focus:border-orange-500/50 focus:ring-4 focus:ring-orange-500/10 px-3 py-2 rounded-md text-xs outline-none transition-all text-slate-700 font-mono leading-relaxed resize-y"
                />
                <p class="text-[10px] text-slate-400 mt-1">
                  可用变量：{book_count}、{chapters}、{book_descriptions}
                </p>
              </div>
              <button
                @click="resetPrompts"
                class="w-full py-1.5 text-[11px] font-medium text-slate-400 hover:text-orange-500 border border-slate-200 hover:border-orange-300 rounded-md transition-colors flex items-center justify-center gap-1"
              >
                <RotateCcw class="w-3 h-3" />
                全部重置为默认提示词
              </button>
            </div>
          </div>

          <div class="bg-slate-50 border border-slate-100 rounded-lg p-3.5">
            <div class="flex items-center gap-2 mb-2">
              <Settings2 class="w-4 h-4 text-slate-400" />
              <span
                class="text-[10px] font-bold text-slate-400 uppercase tracking-widest"
                >预估值</span
              >
            </div>
            <div class="grid grid-cols-3 gap-3">
              <div class="bg-white rounded-md p-2.5 border border-slate-100">
                <p class="text-[18px] font-black text-slate-800">
                  {{ tokenEstimate.toLocaleString() }}
                </p>
                <p class="text-[10px] text-slate-400 font-medium mt-0.5">
                  Token 消耗
                </p>
              </div>
              <div class="bg-white rounded-md p-2.5 border border-slate-100">
                <p class="text-[18px] font-black text-slate-800">
                  ≈¥{{ costEstimate.toFixed(4) }}
                </p>
                <p class="text-[10px] text-slate-400 font-medium mt-0.5">
                  预估费用
                </p>
              </div>
              <div class="bg-white rounded-md p-2.5 border border-slate-100">
                <p class="text-[18px] font-black text-slate-800">
                  {{ timeEstimate }}
                </p>
                <p class="text-[10px] text-slate-400 font-medium mt-0.5">
                  预估耗时
                </p>
              </div>
            </div>
          </div>
        </div>

        <div class="p-4 border-t border-slate-100 flex gap-3 bg-slate-50/50">
          <button
            @click="emit('close')"
            class="flex-1 py-2.5 bg-white border border-slate-200 hover:bg-slate-50 text-slate-600 rounded-md text-sm font-bold transition-colors uppercase tracking-wider"
          >
            取消
          </button>
          <button
            @click="startExport"
            :disabled="!canStart"
            class="flex-1 py-2.5 bg-orange-600 hover:bg-orange-700 disabled:bg-slate-300 disabled:cursor-not-allowed text-white rounded-md text-sm font-bold transition-colors shadow-sm uppercase tracking-wider flex items-center justify-center gap-2"
          >
            <span>开始导出</span>
            <ArrowRight class="w-4 h-4" />
          </button>
        </div>
      </template>

      <!-- Progress State -->
      <template v-if="state === 'progress'">
        <div class="p-6">
          <div class="flex items-center gap-3 mb-6">
            <Loader2 class="w-8 h-8 text-orange-500 animate-spin" />
            <div>
              <h3 class="text-base font-black text-slate-900">正在导出...</h3>
              <p class="text-xs text-slate-400">请耐心等待，不要关闭窗口</p>
            </div>
          </div>

          <div class="mb-2">
            <div class="flex items-center justify-between mb-1.5">
              <span class="text-xs font-medium text-slate-600">{{
                progressMessage
              }}</span>
              <span class="text-xs font-bold text-orange-600"
                >{{ Math.round(progressValue) }}%</span
              >
            </div>
            <div class="w-full bg-slate-100 rounded-full h-3 overflow-hidden">
              <div
                class="h-full rounded-full bg-gradient-to-r from-orange-500 to-orange-400 transition-all duration-300"
                :style="{ width: progressValue + '%' }"
              />
            </div>
          </div>

          <p class="text-[11px] text-slate-400 mt-3 text-center font-medium">
            {{
              progressValue < 50
                ? "正在收集小说数据..."
                : progressValue < 90
                  ? "AI 分析中..."
                  : "处理完成"
            }}
          </p>
        </div>
      </template>

      <!-- Success State -->
      <template v-if="state === 'success'">
        <div class="p-6 text-center">
          <div
            class="w-16 h-16 bg-green-100 rounded-full flex items-center justify-center mx-auto mb-4"
          >
            <CheckCircle class="w-8 h-8 text-green-600" />
          </div>
          <h3 class="text-lg font-black text-slate-900 mb-1">导出成功！</h3>
          <p class="text-xs text-slate-500 mb-4">文件已保存到本地</p>
          <div
            class="bg-slate-50 border border-slate-200 rounded-lg p-3 mb-5 text-left flex items-center gap-3"
          >
            <FileText class="w-5 h-5 text-slate-400 shrink-0" />
            <span class="text-xs text-slate-600 truncate flex-1 font-mono">
              {{ savedFilePath }}
            </span>
          </div>
          <div class="flex gap-3">
            <button
              @click="resetForm"
              class="flex-1 py-2.5 bg-white border border-slate-200 hover:bg-slate-50 text-slate-600 rounded-md text-sm font-bold transition-colors uppercase tracking-wider"
            >
              继续导出
            </button>
            <button
              @click="openFile"
              class="flex-1 py-2.5 bg-orange-600 hover:bg-orange-700 text-white rounded-md text-sm font-bold transition-colors shadow-sm uppercase tracking-wider flex items-center justify-center gap-2"
            >
              <ExternalLink class="w-4 h-4" />
              打开文件
            </button>
          </div>
        </div>
      </template>

      <!-- Error State -->
      <template v-if="state === 'error'">
        <div class="p-6 text-center">
          <div
            class="w-16 h-16 bg-red-100 rounded-full flex items-center justify-center mx-auto mb-4"
          >
            <X class="w-8 h-8 text-red-500" />
          </div>
          <h3 class="text-lg font-black text-slate-900 mb-1">导出失败</h3>
          <div
            class="bg-red-50 border border-red-100 rounded-lg p-3 mb-5 text-left"
          >
            <p class="text-xs text-red-700 leading-relaxed">
              {{ errorMessage }}
            </p>
          </div>
          <div class="flex gap-3">
            <button
              @click="emit('close')"
              class="flex-1 py-2.5 bg-white border border-slate-200 hover:bg-slate-50 text-slate-600 rounded-md text-sm font-bold transition-colors uppercase tracking-wider"
            >
              关闭
            </button>
            <button
              @click="resetForm"
              class="flex-1 py-2.5 bg-orange-600 hover:bg-orange-700 text-white rounded-md text-sm font-bold transition-colors shadow-sm uppercase tracking-wider flex items-center justify-center gap-2"
            >
              <ArrowRight class="w-4 h-4" />
              重试
            </button>
          </div>
        </div>
      </template>
    </div>
  </div>
</template>
