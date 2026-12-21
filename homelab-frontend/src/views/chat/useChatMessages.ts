import { computed, onBeforeUnmount, onMounted, reactive, ref, shallowRef, watch } from 'vue'
import type { Ref } from 'vue'
import { connectChat, readChatPacket, sendChatPacket } from '@/api/chat_api'
import type { ChatMessage, ChatSocketRequest, ChatSocketResponse } from '@/models/chat_interfaces'

const PAGE_SIZE = 50
const SOCKET_TIMEOUT_MS = 15_000

type Operation =
  | { kind: 'history'; channelId: string; cursor: number; edits: Map<string, ChatMessage> }
  | { kind: 'send'; channelId: string }

export function useChatMessages(channelId: Ref<string | null>, token: string) {
  const connection = ref<'connecting' | 'connected' | 'disconnected'>('connecting')
  const messagesByChannel = reactive(new Map<string, ChatMessage[]>())
  const olderCursors = reactive(new Map<string, number>())
  const drafts = reactive(new Map<string, string>())
  const historyErrors = reactive(new Map<string, string>())
  const sendErrors = reactive(new Map<string, string>())
  const pending = shallowRef<Operation | null>(null)
  const leftChannels = new Set<string>()
  const discardedOperations = new WeakSet<Operation>()
  let socket: WebSocket | null = null
  let timer: ReturnType<typeof setTimeout> | undefined

  const messages = computed(() => messagesByChannel.get(channelId.value ?? '') ?? [])
  const historyError = computed(() => historyErrors.get(channelId.value ?? ''))
  const sendError = computed(() => sendErrors.get(channelId.value ?? ''))
  const hasHistory = computed(() => olderCursors.has(channelId.value ?? ''))
  const hasOlder = computed(() => (olderCursors.get(channelId.value ?? '') ?? 0) > 0)
  const canSend = computed(() => connection.value === 'connected' && !pending.value)
  const sending = computed(
    () => pending.value?.kind === 'send' && pending.value.channelId === channelId.value
  )
  const draft = computed({
    get: () => drafts.get(channelId.value ?? '') ?? '',
    set: (value: string) => {
      if (channelId.value) drafts.set(channelId.value, value)
    }
  })

  function merge(id: string, incoming: ChatMessage[], replaceExisting = false) {
    const existing = messagesByChannel.get(id) ?? []
    const byId = new Map(existing.map((message) => [message._id, message]))
    for (const message of incoming) {
      if (replaceExisting || !byId.has(message._id)) byId.set(message._id, message)
    }
    messagesByChannel.set(
      id,
      [...byId.values()].sort((a, b) => a.atomic_id - b.atomic_id)
    )
  }

  function finishOperation() {
    clearTimeout(timer)
    pending.value = null
  }

  function disconnect(current: WebSocket) {
    if (socket !== current) return
    const operation = pending.value
    if (operation?.kind === 'send' && !discardedOperations.has(operation)) {
      sendErrors.set(
        operation.channelId,
        'Delivery could not be confirmed. Check the conversation before sending again.'
      )
    }
    finishOperation()
    connection.value = 'disconnected'
    socket = null
  }

  function handlePacket(packet: ChatSocketResponse) {
    const operation = pending.value
    const discarded = operation !== null && discardedOperations.has(operation)
    switch (packet.type) {
      case 'SendChatMessage':
        if (!leftChannels.has(packet.data.channel_id)) merge(packet.data.channel_id, [packet.data])
        break
      case 'SendUpdatedChatMessage': {
        const message = packet.data
        const id = message.channel_id
        if (leftChannels.has(id)) break
        if (messagesByChannel.get(id)?.some(({ _id }) => _id === message._id)) {
          merge(id, [message], true)
        }
        if (!discarded && operation?.kind === 'history' && operation.channelId === id) {
          operation.edits.set(message._id, message)
        }
        break
      }
      case 'SendChatState': {
        if (operation?.kind !== 'history') return
        if (discarded) {
          finishOperation()
          break
        }
        const { channelId: id, cursor, edits } = operation
        const page = packet.data.filter(
          (message) => message.channel_id === id && message.atomic_id <= cursor
        )
        merge(
          id,
          page.map((message) => edits.get(message._id) ?? message)
        )
        const oldest = Math.min(...page.map((message) => message.atomic_id))
        olderCursors.set(id, page.length === PAGE_SIZE ? oldest - 1 : 0)
        finishOperation()
        break
      }
      case 'MessageCreated':
        if (operation?.kind === 'send' && operation.channelId === packet.data.chat_channel_id) {
          if (!discarded) drafts.delete(operation.channelId)
          finishOperation()
        }
        break
      case 'SendError':
        if (!operation) return
        if (!discarded) {
          const errors = operation.kind === 'history' ? historyErrors : sendErrors
          errors.set(operation.channelId, packet.data.msg)
        }
        finishOperation()
    }
  }

  function reconnect() {
    if (socket) return
    connection.value = 'connecting'
    let current: WebSocket
    try {
      current = connectChat(token)
    } catch {
      connection.value = 'disconnected'
      return
    }
    socket = current
    timer = setTimeout(() => current.close(), SOCKET_TIMEOUT_MS)
    current.addEventListener('open', () => {
      if (socket !== current) return
      clearTimeout(timer)
      // Refresh history after reconnecting to include messages and edits missed offline.
      messagesByChannel.clear()
      olderCursors.clear()
      historyErrors.clear()
      connection.value = 'connected'
    })
    current.addEventListener('message', (event) => {
      if (socket !== current) return
      const packet = readChatPacket(event.data)
      if (packet) handlePacket(packet)
    })
    current.addEventListener('close', () => disconnect(current))
  }

  function request(operation: Operation, packet: ChatSocketRequest) {
    const current = socket
    if (!current || !canSend.value) return
    // History and error packets lack a request ID. Keep one request in flight per socket.
    pending.value = operation
    try {
      sendChatPacket(current, packet)
      // A late response cannot be matched to a later request, so close on timeout.
      timer = setTimeout(() => current.close(), SOCKET_TIMEOUT_MS)
    } catch {
      current.close()
    }
  }

  function loadHistory() {
    const id = channelId.value
    if (!id || !canSend.value) return
    // The backend returns the latest page at or below the given message number.
    const cursor = olderCursors.get(id) ?? Number.MAX_SAFE_INTEGER
    if (cursor <= 0) return
    historyErrors.delete(id)
    request(
      { kind: 'history', channelId: id, cursor, edits: new Map() },
      {
        type: 'GetChatState',
        data: { channel_id: id, atomic_message_id: cursor, message_count: PAGE_SIZE }
      }
    )
  }

  function sendMessage() {
    const id = channelId.value
    const contents = draft.value
    if (!id || !contents.trim() || !canSend.value) return
    sendErrors.delete(id)
    request(
      { kind: 'send', channelId: id },
      {
        type: 'CreateMessage',
        data: { channel_id: id, contents, reply_to: null }
      }
    )
  }

  function forgetChannel(id: string) {
    leftChannels.add(id)
    messagesByChannel.delete(id)
    olderCursors.delete(id)
    drafts.delete(id)
    historyErrors.delete(id)
    sendErrors.delete(id)
    // Drain the outstanding response before sending another request on this socket.
    if (pending.value?.channelId === id) discardedOperations.add(pending.value)
  }

  function resumeChannel(id: string) {
    leftChannels.delete(id)
  }

  watch([channelId, canSend], ([id, available]) => {
    if (id && available && !olderCursors.has(id) && !historyErrors.has(id)) loadHistory()
  })
  onMounted(reconnect)
  onBeforeUnmount(() => {
    const current = socket
    socket = null
    finishOperation()
    current?.close()
  })

  return {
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
  }
}
