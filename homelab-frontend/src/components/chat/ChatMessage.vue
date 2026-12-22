<script setup lang="ts">
import type { ChatMessage } from '@/models/chat_interfaces'
import Timestamp from '@/components/shared/timestamp.vue'

defineProps<{
  message: ChatMessage
  authorName: string
  showHeader: boolean
  sent: boolean
}>()
</script>

<template>
  <li class="chat-message" :class="{ sent }" :data-message-id="message._id">
    <div v-if="showHeader" class="message-header">
      <span>{{ authorName }}</span>
      <Timestamp :timestamp="message.created_at" />
    </div>
    <div class="chat-contents">{{ message.contents }}</div>
  </li>
</template>

<style scoped>
.chat-message {
  align-self: flex-start;
  max-width: 85%;
  min-width: 0;
}

.message-header {
  display: flex;
  flex-wrap: wrap;
  gap: 0.6rem;
  align-items: baseline;
  margin-top: 0.75rem;
}

/*
Uncomment below to swap to an alternating-side style (my messages on right, others on left),
maybe have this be a configurable option?
*/
/* .sent .message-header {
  justify-content: flex-end;
}

 .chat-message.sent {
  align-self: flex-end;
} */

.chat-contents {
  padding: 0.4rem 0.75rem;
  border-radius: 8px;
  background: var(--color-background-mute);
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
.sent .chat-contents {
  background: #153c32;
}
</style>
