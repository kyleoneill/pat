<script setup lang="ts">
import { onBeforeUnmount, ref } from 'vue'
import { isAxiosError } from 'axios'
import { useRoute, useRouter } from 'vue-router'
import { createChatChannel } from '@/api/chat_api'
import type { CreateChatChannelData } from '@/models/chat_interfaces'
import CreateChannelForm from '@/components/chat/CreateChannelForm.vue'
import { useChat } from './chat_context'

const { addJoinedChannel, selectCreatedChannel } = useChat()
const router = useRouter()
const route = useRoute()
const saving = ref(false)
const error = ref('')
let active = true
onBeforeUnmount(() => {
  active = false
})

async function createChannel(data: CreateChatChannelData) {
  if (saving.value) return
  saving.value = true
  error.value = ''
  try {
    const response = await createChatChannel(data)
    if (active && route.name === 'chat-create-channel') {
      selectCreatedChannel(response.data)
      await router.push({ name: 'chat-home' })
    } else {
      addJoinedChannel(response.data)
    }
  } catch (failure) {
    error.value = isAxiosError<{ msg?: string }>(failure)
      ? failure.response?.data?.msg || 'Could not create the channel. Try again.'
      : 'Could not create the channel. Try again.'
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <CreateChannelForm :saving="saving" :error="error" @create="createChannel" />
</template>
