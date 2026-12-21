<script setup lang="ts">
import { computed, ref } from 'vue'

const draft = defineModel<string>({ required: true })
const props = defineProps<{ canSend: boolean; sending: boolean, channelName: string }>()
const emit = defineEmits<{ send: [] }>()
const textarea = ref<HTMLTextAreaElement | null>(null)
const rows = computed(() => Math.min(draft.value.split('\n').length, 10))

function submit() {
  if (!props.canSend || !draft.value.trim()) return
  textarea.value?.focus()
  emit('send')
}

function handleKey(event: KeyboardEvent) {
  if (event.key !== 'Enter' || event.shiftKey || event.isComposing) return
  event.preventDefault()
  submit()
}
</script>

<template>
  <form class="message-input" @submit.prevent="submit">
    <textarea
      ref="textarea"
      v-model="draft"
      aria-label="Message"
      :placeholder="`Message '${props.channelName}'`"
      maxlength="4000"
      :rows="rows"
      :readonly="sending"
      @keydown="handleKey"
    ></textarea>
  </form>
</template>

<style scoped>
.message-input {
  display: flex;
  align-items: flex-end;
  gap: 0.5rem;
}

textarea {
  flex: 1;
  min-width: 0;
  resize: none;
  padding: 0.4rem;
  font: inherit;
  background: #222327;
  color: var(--color-text);
}

textarea:focus {
  outline: 1px solid var(--vt-c-text-dark-2);
}

button {
  padding: 0.4rem 0.75rem;
}
</style>
