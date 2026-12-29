<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import type { ConfirmationRequest } from '@/composables/useConfirmation'

defineProps<ConfirmationRequest>()
const emit = defineEmits<{ confirm: []; cancel: [] }>()
const dialog = ref<HTMLDialogElement | null>(null)

onMounted(() => dialog.value?.showModal())
onBeforeUnmount(() => dialog.value?.close())
</script>

<template>
  <dialog
    ref="dialog"
    aria-labelledby="confirmation-heading"
    aria-describedby="confirmation-message"
    @cancel.prevent="emit('cancel')"
  >
    <form @submit.prevent="emit('confirm')">
      <h2 id="confirmation-heading">Confirm {{ action }}</h2>
      <p id="confirmation-message">
        Are you sure you want to {{ action }} {{ itemType }} '{{ itemName }}'?
      </p>
      <div class="confirmation-actions">
        <button type="button" autofocus @click="emit('cancel')">Cancel</button>
        <button type="submit" :class="{ 'delete-button': action === 'delete' }">{{ action === 'delete' ? 'Delete' : 'Update' }}</button>
      </div>
    </form>
  </dialog>
</template>

<style scoped>
dialog {
  position: fixed;
  inset: 0;
  width: min(30rem, calc(100vw - 2rem));
  max-height: calc(100dvh - 2rem);
  overflow: auto;
  margin: auto;
  padding: 1.5rem;
  border: 1px solid var(--color-border-light);
  border-radius: 8px;
  background: var(--color-background-soft);
  color: var(--color-text);
  font: inherit;
}
dialog::backdrop {
  background: rgb(0 0 0 / 65%);
}
p {
  margin-top: 0.75rem;
  overflow-wrap: anywhere;
}
.confirmation-actions {
  display: flex;
  justify-content: flex-end;
  gap: 0.75rem;
  margin-top: 1.5rem;
}
</style>
