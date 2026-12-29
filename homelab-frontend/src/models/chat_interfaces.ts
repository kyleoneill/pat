import type { ReturnUser } from './user_interfaces'

export enum ChatChannelType {
  Group = 1
}

export interface CreateChatChannelData {
  name?: string
  channel_type: ChatChannelType
  slug: string
}

export interface ListChatChannelsParams {
  my_channels?: boolean
  subscribed?: boolean
}

export interface ChatChannelSubscribeData {
  channel_id: string
}

export interface ChatChannel {
  _id: string
  slug: string
  channel_type: 'DirectMessage' | 'Group' | 'Server'
  name: string | null
  pinned_messages: string[]
  subscribers: ReturnUser[]
  owner_id: string
  created_at: number
  most_recent_message_id: number
}

export interface ChatMessage {
  _id: string
  channel_id: string
  author_id: string
  contents: string
  reply_to: string | null
  reactions: { count: number; emoji: { id: string; name: string } }[]
  pinned: boolean
  created_at: number
  updated_at: number
  atomic_id: number
}

export type ChatSocketRequest =
  | {
      type: 'CreateMessage'
      data: { channel_id: string; contents: string; reply_to: string | null }
    }
  | {
      type: 'GetChatState'
      data: { channel_id: string; atomic_message_id: number; message_count: number }
    }

export type ChatSocketResponse =
  | { type: 'SendChatMessage' | 'SendUpdatedChatMessage'; data: ChatMessage }
  | { type: 'SendChatState'; data: ChatMessage[] }
  | { type: 'MessageCreated'; data: { chat_channel_id: string; atomic_message_id: number } }
  | { type: 'SendError'; data: { status_code: number; msg: string } }
