<script setup lang="ts">
import { ref, watch } from 'vue'
import { ChatChannelType, type CreateChatChannelData } from '@/models/chat_interfaces'

defineProps<{ saving: boolean; error: string }>()
const emit = defineEmits<{ create: [data: CreateChatChannelData]; cancel: [] }>()
const name = ref('')
const slug = ref('')

watch(name, (value) => {
  slug.value = value
    .toLowerCase()
    .normalize('NFC')
    .replace(/[^\p{L}\p{N}\s]/gu, '')
    .trim()
    .replace(/\s+/g, '-')
})

function submit() {
  if (!name.value.trim() || !slug.value.trim()) return
  emit('create', {
    name: name.value.trim(),
    slug: slug.value.trim(),
    channel_type: ChatChannelType.Group
  })
}
</script>

<template>
  <form class="channel-form" @submit.prevent="submit">
    <h2>Create channel</h2>
    <fieldset :disabled="saving">
      <label for="channel-name">Name</label>
      <input id="channel-name" v-model="name" required />
      <label for="channel-slug">Slug</label>
      <input id="channel-slug" v-model="slug" required />
      <p v-if="error" role="alert">{{ error }}</p>
      <div>
        <button type="submit" :disabled="!name.trim() || !slug.trim()">
          {{ saving ? 'Creating…' : 'Create' }}
        </button>
        <button type="button" @click="emit('cancel')">Cancel</button>
      </div>
    </fieldset>
  </form>
</template>

<style scoped>
.channel-form {
  padding: 1rem;
  border: 1px solid var(--color-border);
  border-radius: 6px;
}
fieldset {
  display: grid;
  gap: 0.4rem;
  padding: 0;
  border: 0;
}
input {
  width: min(100%, 22rem);
}
button {
  margin: 0.5rem 0.5rem 0 0;
}
</style>
