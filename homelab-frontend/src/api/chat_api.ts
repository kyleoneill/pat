import axios from 'axios'
import { websocket_base_url } from '@/../config.json'
import type {
  ChatChannel,
  ChatChannelSubscribeData,
  ChatMessage,
  ChatSocketRequest,
  ChatSocketResponse,
  CreateChatChannelData,
  ListChatChannelsParams
} from '@/models/chat_interfaces'

// HTTP: channel metadata and membership
export function createChatChannel(data: CreateChatChannelData) {
  return axios.post<ChatChannel>('/chat/channels', data)
}

export function listChatChannels(params?: ListChatChannelsParams) {
  return axios.get<ChatChannel[]>('/chat/channels', { params })
}

export function getChatChannel(channelId: string) {
  return axios.get<ChatChannel>(`/chat/channels/${encodeURIComponent(channelId)}`)
}

export function chatChannelSubscribe(data: ChatChannelSubscribeData) {
  return axios.put<ChatChannel>('/chat/channels/subscribe', data)
}

export function chatChannelUnsubscribe(data: ChatChannelSubscribeData) {
  return axios.put<ChatChannel>('/chat/channels/unsubscribe', data)
}

// WebSocket: message history, sending, and live updates
export function connectChat(token: string) {
  const query = new URLSearchParams({ auth_token: token })
  return new WebSocket(`${websocket_base_url.replace(/\/$/, '')}/chat/ws?${query}`)
}

function isMessage(value: unknown): value is ChatMessage {
  if (!value || typeof value !== 'object') return false
  const message = value as Partial<ChatMessage>
  return (
    typeof message._id === 'string' &&
    typeof message.channel_id === 'string' &&
    typeof message.author_id === 'string' &&
    typeof message.contents === 'string' &&
    typeof message.created_at === 'number' &&
    Number.isSafeInteger(message.atomic_id)
  )
}

export function readChatPacket(payload: unknown): ChatSocketResponse | null {
  if (typeof payload !== 'string') return null
  try {
    const packet = JSON.parse(payload) as ChatSocketResponse | null
    switch (packet?.type) {
      case 'SendChatState':
        return Array.isArray(packet.data) && packet.data.every(isMessage) ? packet : null
      case 'SendChatMessage':
      case 'SendUpdatedChatMessage':
        return isMessage(packet.data) ? packet : null
      case 'MessageCreated':
        return typeof packet.data?.chat_channel_id === 'string' ? packet : null
      case 'SendError':
        return typeof packet.data?.msg === 'string' ? packet : null
      default:
        return null
    }
  } catch {
    return null
  }
}

export function sendChatPacket(socket: WebSocket, packet: ChatSocketRequest) {
  if (socket.readyState !== WebSocket.OPEN) throw new Error('Chat socket is closed')
  socket.send(JSON.stringify(packet))
}
