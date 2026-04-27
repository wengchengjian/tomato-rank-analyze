<script setup lang="ts">
defineProps<{
  message: string;
}>();
</script>

<template>
  <Transition
    enter-active-class="transition-all duration-300"
    enter-from-class="opacity-0 translate-y-4 -translate-x-1/2"
    enter-to-class="opacity-100 translate-y-0 -translate-x-1/2"
    leave-active-class="transition-all duration-300"
    leave-from-class="opacity-100 translate-y-0 -translate-x-1/2"
    leave-to-class="opacity-0 translate-y-2 -translate-x-1/2"
  >
    <div
      v-if="message"
      class="fixed bottom-6 left-1/2 -translate-x-1/2 bg-slate-900 border border-slate-700 text-white px-5 py-2 rounded-md text-sm font-bold tracking-wide shadow-lg z-[100]"
    >
      {{ message }}
    </div>
  </Transition>
</template>
