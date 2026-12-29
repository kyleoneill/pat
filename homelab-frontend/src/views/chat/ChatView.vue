<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import ChatMessage from '@/components/chat/ChatMessage.vue'
import MessageInput from '@/components/chat/MessageInput.vue'
import { globalState } from '@/stores/store'
import { useChat } from './chat_context'

const OLDER_MESSAGES_THRESHOLD = 120

const { channels, channelId, listing, listError, loadChannels, chatMessages } = useChat()
const timeline = ref<HTMLDivElement | null>(null)
let lastScrollTop = 0
const selectedChannel = computed(() =>
  channels.value.find((channel) => channel._id === channelId.value)
)
const authorNames = computed(() => {
  const names = new Map(
    selectedChannel.value?.subscribers.map(({ id, nickname, username }) => [
      id,
      nickname?.trim() || username
    ])
  )
  const currentUser = globalState.currentUser
  if (currentUser) names.set(currentUser.id, currentUser.nickname?.trim() || currentUser.username)
  return names
})
const {
  connection,
  messages,
  draft,
  historyError,
  sendError,
  hasHistory,
  hasOlder,
  canSend,
  sending,
  reconnect,
  loadHistory,
  sendMessage
} = chatMessages

const rows = computed(() =>
  messages.value.map((message, index, list) => {
    const previous = list[index - 1]
    const sent = globalState.currentUser?.id === message.author_id
    return {
      message,
      sent,
      authorName: authorNames.value.get(message.author_id) ?? 'Unknown user',
      // Show the header for this message if there is no previous message, the previous message had a different author,
      // or the previous message was sent over 5 min prior to this
      showHeader:
        !previous ||
        previous.author_id !== message.author_id ||
        message.created_at - previous.created_at > 5 * 60
    }
  })
)

function handleTimelineScroll(event: Event) {
  const area = event.currentTarget as HTMLDivElement
  if (area !== timeline.value) return
  const top = Math.max(0, area.scrollTop)
  const scrollingUp = top < lastScrollTop
  lastScrollTop = top

  if (
    scrollingUp &&
    top <= OLDER_MESSAGES_THRESHOLD &&
    hasOlder.value &&
    !historyError.value &&
    canSend.value
  ) {
    loadHistory()
  }
}

watch([channelId, messages], async ([id, current], [previousId, previous]) => {
  const area = timeline.value
  const nearBottom = !area || area.scrollHeight - area.scrollTop - area.clientHeight < 48
  const prepended =
    id === previousId && previous[0] && current[0]?.atomic_id < previous[0].atomic_id
  // Anchor to the message text because prepending can change its author header.
  const anchor =
    prepended && area
      ? Array.from(area.querySelectorAll<HTMLElement>('[data-message-id]'))
          .find((row) => row.offsetTop + row.offsetHeight > area.scrollTop)
          ?.querySelector<HTMLElement>('.chat-contents')
      : undefined
  const anchorOffset = anchor?.offsetTop
  await nextTick()
  const updated = timeline.value
  if (!updated || id !== channelId.value) return
  if (anchor && anchorOffset !== undefined && updated.contains(anchor)) {
    updated.scrollTop += anchor.offsetTop - anchorOffset
  } else if (id !== previousId || nearBottom) {
    updated.scrollTop = updated.scrollHeight
  }
  // The resulting scroll event should not be treated as user scrolling.
  lastScrollTop = Math.max(0, updated.scrollTop)
})

onMounted(() => {
  const area = timeline.value
  if (area) {
    area.scrollTop = area.scrollHeight
    lastScrollTop = Math.max(0, area.scrollTop)
  }
})
</script>

<template>
  <div class="chat-container">
    <!-- Chat channel sidebar -->
    <nav class="channel-list" aria-label="Chat channels">
      <h2>Channels</h2>
      <p v-if="listing" role="status">Loading channels…</p>
      <div v-if="listError" role="alert">
        <p>{{ listError }}</p>
        <button type="button" @click="loadChannels">Retry</button>
      </div>
      <ul>
        <li v-for="channel in channels" :key="channel._id">
          <button
            type="button"
            class="channel-button"
            :aria-current="channelId === channel._id ? 'true' : undefined"
            @click="channelId = channel._id"
          >
            {{ channel.name || channel.slug }}
          </button>
        </li>
      </ul>
    </nav>

    <!-- Chat main content area -->
    <section class="chat-area" aria-label="Conversation">
      <p v-if="connection === 'connecting'" role="status">Connecting to chat…</p>
      <div v-else-if="connection === 'disconnected'" class="connection-status" role="status">
        Chat is disconnected. <button type="button" @click="reconnect">Reconnect</button>
      </div>

      <!-- Main chat view when a channel is selected -->
      <template v-if="selectedChannel">
        <h2>{{ selectedChannel.name || selectedChannel.slug }}</h2>
        <div
          :key="selectedChannel._id"
          ref="timeline"
          class="messages-area"
          @scroll.passive="handleTimelineScroll"
        >
          <div v-if="historyError" role="alert">
            <p>{{ historyError }}</p>
            <button type="button" :disabled="!canSend" @click="loadHistory">Retry history</button>
          </div>
          <p v-else-if="connection === 'connected' && !hasHistory" role="status">
            Loading messages…
          </p>
          <p v-else-if="hasHistory && !messages.length">No messages yet.</p>
          <ol class="message-list" aria-label="Messages">
            <ChatMessage v-for="row in rows" :key="row.message._id" v-bind="row" />
          </ol>
        </div>
        <p v-if="sendError" role="alert">{{ sendError }}</p>
        <MessageInput
          v-model="draft"
          :channel-name="selectedChannel.name || selectedChannel.slug"
          :can-send="canSend"
          :sending="sending"
          @send="sendMessage"
        />
      </template>
      <p v-else-if="!listing && !listError">Create or join a channel to start chatting.</p>
    </section>

    <!-- Show subscribers for the current channel -->
    <aside v-if="selectedChannel" class="member-list" aria-labelledby="channel-members-heading">
      <h2 id="channel-members-heading">Chat Members</h2>
      <ul v-if="selectedChannel.subscribers.length">
        <li v-for="member in selectedChannel.subscribers" :key="member.id">
          {{ authorNames.get(member.id) }}
        </li>
      </ul>
      <p v-else>No members to display.</p>
    </aside>
  </div>
</template>

<style scoped>
.chat-container {
  display: grid;
  grid-template-columns: minmax(9rem, 13rem) minmax(0, 1fr);
  gap: 1rem;
  width: 100%;
}

.channel-list {
  border-right: 1px solid var(--color-border);
  padding-right: 0.75rem;
  min-width: 0;
}
.channel-list ul,
.message-list {
  list-style: none;
  padding: 0;
  margin-right: 0.5vw; /* Margin so the scroll bar is not touching a message when they're rendering with an alternating style */
}
.channel-list ul {
  margin-top: 0.75rem;
}
.channel-button {
  width: 100%;
  text-align: left;
  overflow-wrap: anywhere;
  margin-block: 0.15rem;
}
.chat-area {
  height: calc(100dvh - 4vh - 1rem);
  min-height: 23rem;
  display: flex;
  flex-direction: column;
  gap: 0.6rem;
}
.messages-area {
  flex: 1;
  overflow: auto;
  position: relative;
  overflow-anchor: none;
}
.message-list {
  display: flex;
  flex-direction: column;
  gap: 0.2rem;
  padding: 0.4rem 0.25rem 0.4rem 0;
}

.member-list {
  grid-column: -2 / -1;
  align-self: start;
  min-width: 200px;
  height: calc(100dvh - 4vh - 1rem);
  overflow-y: auto;
  border-top: 1px solid var(--color-border);
  padding: 0.75rem;
}
.member-list ul {
  list-style: none;
  padding: 0;
}
.member-list li {
  padding-block: 0.25rem;
  overflow-wrap: anywhere;
  font-size: var(--small-text-size);
}

@container (min-width: 54rem) {
  .chat-container:has(> .member-list) {
    grid-template-columns: minmax(9rem, 13rem) minmax(0, 1fr) 12rem;
  }
  .member-list {
    grid-column: auto;
    max-height: calc(100dvh - 4vh - 1rem);
    border-top: 0;
    border-left: 1px solid var(--color-border);
    padding-top: 0;
  }
}
@container (max-width: 38rem) {
  .chat-container {
    grid-template-columns: 1fr;
  }
  .channel-list {
    border-right: 0;
  }
  .channel-list ul {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem;
  }
  .chat-area {
    height: 70vh;
  }
}
</style>
