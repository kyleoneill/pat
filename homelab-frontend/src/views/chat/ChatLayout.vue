<script setup lang="ts">
import { onMounted, provide, ref } from 'vue'
import { RouterView } from 'vue-router'
import { listChatChannels } from '@/api/chat_api'
import type { ChatChannel } from '@/models/chat_interfaces'
import { globalState } from '@/stores/store'
import { useChatMessages } from './useChatMessages'
import { chatKey } from './chat_context'

const channels = ref<ChatChannel[]>([])
const channelId = ref<string | null>(null)
const listing = ref(false)
const listError = ref('')
const channelChanges = new Map<string, ChatChannel | null>()
const chatMessages = useChatMessages(channelId, globalState.token)

async function loadChannels() {
  if (listing.value) return
  listing.value = true
  channelChanges.clear()
  listError.value = ''
  try {
    const { data } = await listChatChannels({ subscribed: true })
    const byId = new Map(data.map((channel) => [channel._id, channel]))
    // Apply membership changes completed while this HTTP snapshot was in flight.
    for (const [id, channel] of channelChanges) {
      if (channel) byId.set(id, channel)
      else byId.delete(id)
    }
    channels.value = [...byId.values()]
    channelId.value ??= channels.value[0]?._id ?? null
  } catch {
    listError.value = 'Could not load your channels.'
  } finally {
    listing.value = false
    channelChanges.clear()
  }
}

function addJoinedChannel(channel: ChatChannel) {
  chatMessages.resumeChannel(channel._id)
  channels.value = [...channels.value.filter(({ _id }) => _id !== channel._id), channel]
  if (listing.value) channelChanges.set(channel._id, channel)
  channelId.value ??= channel._id
}

function removeLeftChannel(id: string) {
  chatMessages.forgetChannel(id)
  channels.value = channels.value.filter(({ _id }) => _id !== id)
  if (listing.value) channelChanges.set(id, null)
  if (channelId.value === id) channelId.value = channels.value[0]?._id ?? null
}

provide(chatKey, {
  channels,
  channelId,
  listing,
  listError,
  loadChannels,
  chatMessages,
  addJoinedChannel,
  removeLeftChannel,
  selectCreatedChannel(channel) {
    addJoinedChannel(channel)
    channelId.value = channel._id
  }
})

onMounted(loadChannels)
</script>

<template>
  <div class="chat-layout">
    <RouterView />
  </div>
</template>

<style scoped>
/* Let Chat use the viewport while keeping navigation at its intrinsic width. */
:global(#app:has(.chat-layout)) {
  display: block;
}
:global(.app:has(.chat-layout)) {
  grid-template-columns: max-content minmax(0, 1fr);
}
:global(main:has(> .chat-layout)) {
  min-width: 0;
  container-type: inline-size;
}
.chat-layout {
  width: 100%;
  min-width: 0;
}
.chat-layout > :deep(.channel-form),
.chat-layout > :deep(.manage-channels) {
  max-width: 50rem;
}
</style>
