<script setup lang="ts">
import { ref, watch } from 'vue'

const draft = defineModel<string>({ required: true })
const props = defineProps<{ canSend: boolean; sending: boolean; channelName: string }>()
const emit = defineEmits<{ send: [] }>()
const textarea = ref<HTMLTextAreaElement | null>(null)

function resizeTextarea() {
  const input = textarea.value
  if (!input) return
  const scrollTop = input.scrollTop
  input.style.height = ''
  if (!input.value) return

  // Measure wrapped text at full width, then let overflow scroll at the height limit.
  input.style.overflowY = 'hidden'
  const verticalBorders = input.offsetHeight - input.clientHeight
  input.style.height = `${input.scrollHeight + verticalBorders}px`
  input.style.overflowY = ''
  input.scrollTop = scrollTop
}

watch([draft, textarea], resizeTextarea, { flush: 'post' })
watch(textarea, (input, _, onCleanup) => {
  if (!input || typeof ResizeObserver === 'undefined') return
  let width = input.offsetWidth
  const observer = new ResizeObserver(() => {
    const nextWidth = input.offsetWidth
    if (nextWidth === width) return
    width = nextWidth
    resizeTextarea()
  })
  observer.observe(input)
  onCleanup(() => observer.disconnect())
})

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
      rows="1"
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
  max-height: calc(10lh + 0.8rem + 2px);
  overflow-y: auto;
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
