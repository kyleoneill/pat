import { inject, type InjectionKey, type Ref } from 'vue'
import type { ChatChannel } from '@/models/chat_interfaces'
import type { useChatMessages } from './useChatMessages'

export const chatKey: InjectionKey<{
  channels: Ref<ChatChannel[]>
  channelId: Ref<string | null>
  listing: Ref<boolean>
  listError: Ref<string>
  loadChannels: () => Promise<void>
  chatMessages: ReturnType<typeof useChatMessages>
  addJoinedChannel: (channel: ChatChannel) => void
  removeLeftChannel: (id: string) => void
  selectCreatedChannel: (channel: ChatChannel) => void
}> = Symbol('chat-channels')

export function useChat() {
  const context = inject(chatKey)
  if (!context) throw new Error('Chat pages must be rendered within the Chat route')
  return context
}
