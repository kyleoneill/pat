<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { isAxiosError } from 'axios'
import { chatChannelSubscribe, chatChannelUnsubscribe, listChatChannels } from '@/api/chat_api'
import type { ChatChannel } from '@/models/chat_interfaces'
import { globalState } from '@/stores/store'
import { useChat } from './chat_context'

const { channels, listing, listError, loadChannels, addJoinedChannel, removeLeftChannel } =
  useChat()
const userId = computed(() => globalState.currentUser?.id)
const available = ref<ChatChannel[]>([])
const loading = ref(false)
const browseError = ref(false)
const actionError = ref('')
const pendingId = ref<string | null>(null)
const joinable = computed(() =>
  available.value.filter(
    (channel) =>
      channel.channel_type !== 'DirectMessage' &&
      !channels.value.some(({ _id }) => _id === channel._id)
  )
)

async function browse() {
  if (loading.value || pendingId.value) return
  loading.value = true
  browseError.value = false
  try {
    const { data } = await listChatChannels({ subscribed: false })
    available.value = data
  } catch {
    browseError.value = true
  } finally {
    loading.value = false
  }
}

async function changeMembership(channel: ChatChannel, action: 'join' | 'leave') {
  if (pendingId.value || loading.value) return
  if (action === 'leave' && (!userId.value || channel.owner_id === userId.value)) return
  pendingId.value = channel._id
  actionError.value = ''
  const request = action === 'join' ? chatChannelSubscribe : chatChannelUnsubscribe
  try {
    const { data } = await request({ channel_id: channel._id })
    available.value = available.value.filter(({ _id }) => _id !== channel._id)
    if (action === 'join') {
      addJoinedChannel(data)
    } else {
      available.value.push(data)
      removeLeftChannel(channel._id)
    }
  } catch (error) {
    const fallback = `Could not ${action} ${channel.name || channel.slug}. Try again.`
    actionError.value = isAxiosError<{ msg?: string }>(error)
      ? error.response?.data?.msg || fallback
      : fallback
  } finally {
    pendingId.value = null
  }
}

onMounted(browse)
</script>

<template>
  <section id="manage-channels" class="manage-channels" aria-labelledby="manage-channels-title">
    <header>
      <h2 id="manage-channels-title">Manage channels</h2>
    </header>
    <div class="channel-directory">
      <p v-if="actionError" role="alert">{{ actionError }}</p>
      <h3>Browse channels</h3>
      <p v-if="loading" role="status">Loading available channels…</p>
      <div v-else-if="browseError" role="alert">
        Could not load available channels.
        <button type="button" :disabled="!!pendingId" @click="browse">Retry browsing</button>
      </div>
      <p v-else-if="!joinable.length">No channels available to join.</p>
      <ul v-if="!loading && joinable.length">
        <li v-for="channel in joinable" :key="channel._id">
          <span>{{ channel.name || channel.slug }}</span>
          <button
            type="button"
            :disabled="!!pendingId"
            :aria-label="`Join ${channel.name || channel.slug}`"
            @click="changeMembership(channel, 'join')"
          >
            {{ pendingId === channel._id ? 'Joining…' : 'Join' }}
          </button>
        </li>
      </ul>
      <h3>Your channels</h3>
      <p v-if="listing" role="status">Loading your channels…</p>
      <div v-else-if="listError" role="alert">
        {{ listError }}
        <button type="button" :disabled="!!pendingId" @click="loadChannels">
          Retry your channels
        </button>
      </div>
      <p v-else-if="!channels.length">You haven’t joined any channels.</p>
      <ul v-if="channels.length">
        <li v-for="channel in channels" :key="channel._id">
          <span>{{ channel.name || channel.slug }}</span>
          <small v-if="channel.owner_id === userId">Owner</small>
          <button
            v-else-if="userId"
            type="button"
            :disabled="!!pendingId || loading"
            :aria-label="`Leave ${channel.name || channel.slug}`"
            @click="changeMembership(channel, 'leave')"
          >
            {{ pendingId === channel._id ? 'Leaving…' : 'Leave' }}
          </button>
        </li>
      </ul>
    </div>
  </section>
</template>

<style scoped>
.manage-channels {
  border: 1px solid var(--color-border);
  border-radius: 6px;
  padding: 0.6rem;
}
header,
li {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
}
header {
  margin-bottom: 0.25rem;
}
.channel-directory {
  max-height: 70dvh;
  overflow: auto;
  padding-right: 0.25rem;
}
ul {
  list-style: none;
  padding: 0;
}
li {
  padding: 0.3rem 0;
  border-bottom: 1px solid var(--color-border);
}
li span {
  min-width: 0;
  overflow-wrap: anywhere;
}
li button {
  flex-shrink: 0;
}
h3 {
  margin-top: 0.4rem;
}
</style>
