<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import { isAxiosError } from 'axios'
import { createChatChannel, listChatChannels } from '@/api/chat_api'
import ChatMessage from '@/components/chat/ChatMessage.vue'
import CreateChannelForm from '@/components/chat/CreateChannelForm.vue'
import ManageChannels from '@/components/chat/ManageChannels.vue'
import MessageInput from '@/components/chat/MessageInput.vue'
import type { ChatChannel, CreateChatChannelData } from '@/models/chat_interfaces'
import { globalState } from '@/stores/store'
import { useChatMessages } from './useChatMessages'

const OLDER_MESSAGES_THRESHOLD = 120

const channels = ref<ChatChannel[]>([])
const channelId = ref<string | null>(null)
const listing = ref(false)
const listError = ref('')
const creating = ref(false)
const managing = ref(false)
const saving = ref(false)
const createError = ref('')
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
  sendMessage,
  forgetChannel,
  resumeChannel
} = useChatMessages(channelId, globalState.token)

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

async function loadChannels() {
  listing.value = true
  listError.value = ''
  try {
    const { data } = await listChatChannels({ subscribed: true })
    const byId = new Map(data.map((channel) => [channel._id, channel]))
    // A channel may have been created while the list request was in flight.
    for (const channel of channels.value) {
      if (!byId.has(channel._id)) byId.set(channel._id, channel)
    }
    channels.value = [...byId.values()]
    channelId.value ??= channels.value[0]?._id ?? null
  } catch {
    listError.value = 'Could not load your channels.'
  } finally {
    listing.value = false
  }
}

async function createChannel(data: CreateChatChannelData) {
  if (saving.value) return
  saving.value = true
  createError.value = ''
  try {
    const { data: channel } = await createChatChannel(data)
    channels.value = [...channels.value.filter(({ _id }) => _id !== channel._id), channel]
    channelId.value = channel._id
    creating.value = false
  } catch (error) {
    createError.value = isAxiosError<{ msg?: string }>(error)
      ? error.response?.data?.msg || 'Could not create the channel. Try again.'
      : 'Could not create the channel. Try again.'
  } finally {
    saving.value = false
  }
}

function openCreateForm() {
  createError.value = ''
  creating.value = true
}

function addJoinedChannel(channel: ChatChannel) {
  resumeChannel(channel._id)
  channels.value = [...channels.value.filter(({ _id }) => _id !== channel._id), channel]
  channelId.value ??= channel._id
}

function removeLeftChannel(id: string) {
  forgetChannel(id)
  channels.value = channels.value.filter(({ _id }) => _id !== id)
  if (channelId.value === id) channelId.value = channels.value[0]?._id ?? null
}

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

onMounted(loadChannels)
</script>

<template>
  <div class="chat-container">
    <!-- Chat channel sidebar -->
    <nav class="channel-list" aria-label="Chat channels">
      <h2>Channels</h2>
      <div class="channel-actions">
        <button type="button" :disabled="creating || managing" @click="openCreateForm">
          Create channel
        </button>
        <button
          type="button"
          :disabled="creating || managing || listing"
          :aria-expanded="managing"
          @click="managing = true"
        >
          Manage channels
        </button>
      </div>
      <hr />
      <p v-if="listing" role="status">Loading channels…</p>
      <div v-if="listError" role="alert">
        <p>{{ listError }}</p>
        <button type="button" :disabled="managing" @click="loadChannels">Retry</button>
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
      
      <!-- Channel management views -->
      <CreateChannelForm
        v-if="creating"
        :saving="saving"
        :error="createError"
        @create="createChannel"
        @cancel="creating = false"
      />
      <ManageChannels
        v-if="managing"
        :channels="channels"
        :user-id="globalState.currentUser?.id"
        @joined="addJoinedChannel"
        @left="removeLeftChannel"
        @close="managing = false"
      />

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
        <MessageInput v-model="draft" :channel-name="selectedChannel.name || selectedChannel.slug" :can-send="canSend" :sending="sending" @send="sendMessage" />
      </template>
      <p v-else-if="!listing && !listError && !creating && !managing">
        Create or join a channel to start chatting.
      </p>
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
/* Let Chat use the viewport while keeping the navigation at its intrinsic width. */
:global(#app:has(.chat-container)) {
  display: block;
}
:global(.app:has(.chat-container)) {
  grid-template-columns: max-content minmax(0, 1fr);
}
:global(main:has(> .chat-container)) {
  min-width: 0;
  container-type: inline-size;
}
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
.channel-list hr {
  margin: 1rem 0 1rem 0;
}

.channel-actions {
  display: grid;
  gap: 0.35rem;
  margin-top: 0.5rem;
}
.channel-button {
  width: 100%;
  text-align: left;
  overflow-wrap: anywhere;
  padding: 0.4rem;
  margin-block: 0.15rem;
}
.channel-button[aria-current] {
  background: #153c32;
  color: var(--color-text);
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
  max-height: calc(100dvh - 4vh - 1rem);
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

button {
  font: inherit;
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
