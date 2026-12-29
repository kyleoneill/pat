import axios from 'axios'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { flushPromises, mount, type VueWrapper } from '@vue/test-utils'
import { createMemoryHistory, createRouter, RouterView, type Router } from 'vue-router'
import type {
  ChatChannel,
  ChatMessage,
  ChatSocketRequest,
  ChatSocketResponse
} from '@/models/chat_interfaces'
import { globalState } from '@/stores/store'
import ChatLayout from '../ChatLayout.vue'
import chatRoutes from '@/router/chat_routes'

class TestSocket extends EventTarget {
  static OPEN = 1
  static instances: TestSocket[] = []
  readyState = 0
  sent: ChatSocketRequest[] = []

  constructor(readonly url: string) {
    super()
    TestSocket.instances.push(this)
  }

  open() {
    this.readyState = TestSocket.OPEN
    this.dispatchEvent(new Event('open'))
  }

  close() {
    this.readyState = 3
    this.dispatchEvent(new Event('close'))
  }

  send(data: string) {
    expect(this.readyState).toBe(TestSocket.OPEN)
    this.sent.push(JSON.parse(data))
  }

  receive(packet: ChatSocketResponse) {
    this.dispatchEvent(new MessageEvent('message', { data: JSON.stringify(packet) }))
  }
}

const self = { id: 'me', username: 'Alex', nickname: '' }
const other = { id: 'other', username: 'Sam', nickname: 'Sammy' }

function channel(id: string, name: string): ChatChannel {
  return {
    _id: id,
    name,
    slug: id,
    channel_type: 'Group',
    owner_id: self.id,
    subscribers: [self, other],
    pinned_messages: [],
    created_at: 1700000000,
    most_recent_message_id: 0
  }
}

function message(
  id: number,
  channelId = 'general',
  author = other,
  contents = `Message ${id}`
): ChatMessage {
  return {
    _id: `${channelId}-${id}`,
    channel_id: channelId,
    author_id: author.id,
    contents,
    atomic_id: id,
    created_at: 1700000000 + id,
    updated_at: 1700000000 + id,
    reactions: [],
    pinned: false,
    reply_to: null
  }
}

let wrapper: VueWrapper
let router: Router

async function start(attachTo?: HTMLElement, path = '/chat') {
  router = createRouter({
    history: createMemoryHistory(),
    routes: [{ ...chatRoutes[0], component: ChatLayout }]
  })
  await router.push(path)
  await router.isReady()
  wrapper = mount(RouterView, { attachTo, global: { plugins: [router] } })
  await flushPromises()
  return TestSocket.instances[TestSocket.instances.length - 1]
}

async function navigate(path: string) {
  await router.push(path)
  await flushPromises()
}

async function click(label: string) {
  const button = wrapper.findAll('button').find((candidate) => candidate.text() === label)
  if (!button) throw new Error(`Button not found: ${label}`)
  await button.trigger('click')
  await flushPromises()
}

async function history(socket: TestSocket, data: ChatMessage[]) {
  socket.receive({ type: 'SendChatState', data })
  await flushPromises()
}

beforeEach(() => {
  TestSocket.instances = []
  vi.stubGlobal('WebSocket', TestSocket)
  globalState.setToken('test&token')
  globalState.setCurrentUser(self)
  vi.spyOn(axios, 'get').mockResolvedValue({
    data: [channel('general', 'General'), channel('offtopic', 'Off topic')]
  })
})

afterEach(() => {
  wrapper?.unmount()
  globalState.setToken('')
  globalState.currentUser = null
  vi.restoreAllMocks()
  vi.unstubAllGlobals()
})

describe('ChatView', () => {
  it('offers a retry for joined-channel loading failures on the management page', async () => {
    vi.mocked(axios.get)
      .mockImplementationOnce((_url, config) =>
        config?.params.subscribed
          ? Promise.reject(new Error('Offline'))
          : Promise.resolve({ data: [] })
      )
      .mockImplementationOnce((_url, config) =>
        config?.params.subscribed
          ? Promise.reject(new Error('Offline'))
          : Promise.resolve({ data: [] })
      )
      .mockResolvedValueOnce({ data: [channel('general', 'General')] })
    await start(undefined, '/chat/channels/manage')
    expect(wrapper.get('[role="alert"]').text()).toContain('Could not load your channels')
    expect(wrapper.text()).not.toContain('You haven’t joined any channels.')
    await click('Retry your channels')
    expect(wrapper.find('[role="alert"]').exists()).toBe(false)
    expect(wrapper.text()).toContain('General')
    expect(wrapper.find('[aria-label="Chat channels"]').exists()).toBe(false)
  })

  it('browses and joins channels over HTTP, then removes a channel after leaving it', async () => {
    const available = { ...channel('shared', 'Shared'), owner_id: other.id, subscribers: [other] }
    vi.mocked(axios.get)
      .mockResolvedValueOnce({ data: [channel('general', 'General')] })
      .mockResolvedValueOnce({ data: [available] })
    const put = vi
      .spyOn(axios, 'put')
      .mockResolvedValueOnce({ data: { ...available, subscribers: [other, self] } })
      .mockResolvedValueOnce({ data: available })
    const socket = await start()
    socket.open()
    await flushPromises()
    await history(socket, [])
    await wrapper.get('textarea').setValue('Keep this draft')

    await navigate('/chat/channels/manage')
    expect(wrapper.find('[aria-label="Chat channels"]').exists()).toBe(false)
    expect(wrapper.find('[aria-label="Conversation"]').exists()).toBe(false)
    expect(wrapper.find('.member-list').exists()).toBe(false)
    expect(axios.get).toHaveBeenLastCalledWith('/chat/channels', { params: { subscribed: false } })
    expect(wrapper.find('[aria-label="Leave General"]').exists()).toBe(false)
    await wrapper.get('[aria-label="Join Shared"]').trigger('click')
    await flushPromises()
    expect(put).toHaveBeenNthCalledWith(1, '/chat/channels/subscribe', { channel_id: 'shared' })
    expect(wrapper.find('[aria-label="Join Shared"]').exists()).toBe(false)
    await navigate('/chat')
    expect(wrapper.get('[aria-current="true"]').text()).toBe('General')
    await click('Shared')
    expect(socket.sent[1]).toMatchObject({ type: 'GetChatState', data: { channel_id: 'shared' } })
    await history(socket, [message(1, 'shared')])
    expect(wrapper.find('.chat-message').exists()).toBe(true)

    await navigate('/chat/channels/manage')
    await wrapper.get('[aria-label="Leave Shared"]').trigger('click')
    await flushPromises()
    expect(put).toHaveBeenNthCalledWith(2, '/chat/channels/unsubscribe', { channel_id: 'shared' })
    expect(wrapper.find('.chat-message').exists()).toBe(false)
    expect(wrapper.find('[aria-label="Join Shared"]').exists()).toBe(true)
    await navigate('/chat')
    expect(wrapper.findAll('.channel-button').map((button) => button.text())).toEqual(['General'])
    expect(wrapper.get('[aria-current="true"]').text()).toBe('General')
    expect(wrapper.get<HTMLTextAreaElement>('textarea').element.value).toBe('Keep this draft')
    expect(TestSocket.instances).toHaveLength(1)
  })

  it('keeps membership after a failed leave and discards stale history across a successful leave and rejoin', async () => {
    const shared = { ...channel('shared', 'Shared'), owner_id: other.id }
    vi.mocked(axios.get)
      .mockResolvedValueOnce({ data: [shared] })
      .mockResolvedValueOnce({ data: [] })
    vi.spyOn(axios, 'put')
      .mockRejectedValueOnce(new Error('Offline'))
      .mockResolvedValueOnce({ data: { ...shared, subscribers: [other] } })
      .mockResolvedValueOnce({ data: shared })
    const socket = await start()
    socket.open()
    await flushPromises()
    await navigate('/chat/channels/manage')
    await wrapper.get('[aria-label="Leave Shared"]').trigger('click')
    await flushPromises()
    expect(wrapper.get('[role="alert"]').text()).toContain('Could not leave Shared')
    expect(wrapper.find('[aria-label="Leave Shared"]').exists()).toBe(true)
    await wrapper.get('[aria-label="Leave Shared"]').trigger('click')
    await flushPromises()
    expect(wrapper.find('[aria-current="true"]').exists()).toBe(false)
    await wrapper.get('[aria-label="Join Shared"]').trigger('click')
    await flushPromises()
    expect(wrapper.find('[aria-label="Leave Shared"]').exists()).toBe(true)
    expect(socket.sent).toHaveLength(1)
    await history(socket, [message(1, 'shared')])
    expect(wrapper.find('.chat-message').exists()).toBe(false)
    expect(socket.sent).toHaveLength(2)
    await history(socket, [message(2, 'shared')])
    await navigate('/chat')
    expect(wrapper.get('.chat-message').text()).toContain('Message 2')
  })

  it('creates a group channel over HTTP, keeps the form after failure, and selects the saved channel', async () => {
    const post = vi
      .spyOn(axios, 'post')
      .mockRejectedValueOnce(new Error('Offline'))
      .mockResolvedValueOnce({ data: channel('movie-night', 'Movie Night!') })
    const socket = await start(undefined, '/chat/channels/new')
    expect(wrapper.find('[aria-label="Chat channels"]').exists()).toBe(false)
    expect(wrapper.find('[aria-label="Conversation"]').exists()).toBe(false)
    expect(wrapper.find('.member-list').exists()).toBe(false)
    expect(axios.get).toHaveBeenCalledWith('/chat/channels', { params: { subscribed: true } })
    expect(new URL(socket.url).searchParams.get('auth_token')).toBe('test&token')
    await wrapper.get('#channel-name').setValue('Movie Night!')
    await wrapper.get('.channel-form').trigger('submit')
    await flushPromises()
    expect(wrapper.get('[role="alert"]').text()).toContain('Could not create')
    expect(wrapper.get<HTMLInputElement>('#channel-name').element.value).toBe('Movie Night!')
    await wrapper.get('.channel-form').trigger('submit')
    await flushPromises()
    expect(post).toHaveBeenLastCalledWith('/chat/channels', {
      name: 'Movie Night!',
      slug: 'movie-night',
      channel_type: 1
    })
    expect(wrapper.get('[aria-current="true"]').text()).toBe('Movie Night!')
    expect(wrapper.find('.channel-form').exists()).toBe(false)
    expect(router.currentRoute.value.name).toBe('chat-home')
    expect(TestSocket.instances).toHaveLength(1)
    expect(socket.sent).toEqual([])
    socket.open()
    await flushPromises()
    expect(socket.sent[0]).toMatchObject({
      type: 'GetChatState',
      data: { channel_id: 'movie-night' }
    })
  })

  it('renders history and live messages once, in order, with author groups and literal multiline text', async () => {
    const socket = await start()
    socket.open()
    await flushPromises()
    const first = message(1, 'general', other, 'First\n<em>literal</em>')
    const second = message(2)
    const third = message(3, 'general', self)
    socket.receive({ type: 'SendChatMessage', data: third })
    socket.receive({ type: 'SendChatMessage', data: second })
    await history(socket, [second, first])
    const rows = wrapper.findAll('.chat-message')
    expect(rows.map((row) => row.attributes('data-message-id'))).toEqual([
      'general-1',
      'general-2',
      'general-3'
    ])
    expect(rows[0].get('.chat-contents').element.textContent).toBe('First\n<em>literal</em>')
    expect(rows[0].find('em').exists()).toBe(false)
    expect(rows[0].get('.message-header > span').text()).toBe('Sammy')
    expect(rows[1].find('.message-header').exists()).toBe(false)
    expect(rows[2].get('.message-header > span').text()).toBe('Alex')
    expect(rows[2].classes()).toContain('sent')
    expect(wrapper.findAll('.member-list li').map((member) => member.text())).toEqual([
      'Alex',
      'Sammy'
    ])
    globalState.setCurrentUser({ ...self, nickname: 'Lex' })
    await flushPromises()
    expect(rows[2].get('.message-header > span').text()).toBe('Lex')
    expect(wrapper.get('.member-list li').text()).toBe('Lex')

    socket.receive({ type: 'SendUpdatedChatMessage', data: { ...first, contents: 'Edited' } })
    socket.receive({ type: 'SendChatMessage', data: first })
    await flushPromises()
    expect(wrapper.findAll('.chat-message')).toHaveLength(3)
    expect(wrapper.get('[data-message-id="general-1"] .chat-contents').text()).toBe('Edited')
  })

  it('handles channel switches while another channel is loading, including empty history packets', async () => {
    vi.mocked(axios.get).mockResolvedValueOnce({
      data: [
        channel('general', 'General'),
        { ...channel('offtopic', 'Off topic'), subscribers: [self] }
      ]
    })
    const socket = await start()
    socket.open()
    await flushPromises()
    await click('Off topic')
    expect(wrapper.findAll('.member-list li').map((member) => member.text())).toEqual(['Alex'])
    expect(socket.sent).toHaveLength(1)
    await history(socket, [])
    expect(socket.sent[1]).toMatchObject({ type: 'GetChatState', data: { channel_id: 'offtopic' } })
    socket.receive({
      type: 'SendChatMessage',
      data: message(1, 'general', other, 'Only in General')
    })
    await history(socket, [message(1, 'offtopic', other, 'Only off topic')])
    expect(wrapper.text()).toContain('Only off topic')
    expect(wrapper.text()).not.toContain('Only in General')
    await click('General')
    expect(wrapper.findAll('.member-list li').map((member) => member.text())).toEqual([
      'Alex',
      'Sammy'
    ])
    expect(wrapper.text()).toContain('Only in General')
    expect(wrapper.text()).not.toContain('Only off topic')
    expect(socket.sent).toHaveLength(2)
  })

  it('loads older pages near the top, keeps the message position, and stops at the end of history', async () => {
    const socket = await start()
    socket.open()
    await flushPromises()
    const timeline = wrapper.get<HTMLDivElement>('.messages-area')
    Object.defineProperty(timeline.element, 'scrollHeight', { value: 2000 })
    await history(
      socket,
      Array.from({ length: 50 }, (_, index) => message(index + 53))
    )

    async function scrollTo(top: number) {
      timeline.element.scrollTop = top
      await timeline.trigger('scroll')
    }

    await timeline.trigger('scroll')
    await scrollTo(160)
    expect(socket.sent).toHaveLength(1)
    await scrollTo(90)
    await scrollTo(70)
    expect(socket.sent).toHaveLength(2)
    expect(socket.sent[1]).toMatchObject({ type: 'GetChatState', data: { atomic_message_id: 52 } })

    const anchorRow = wrapper.get<HTMLElement>('[data-message-id="general-53"]').element
    Object.defineProperty(anchorRow, 'offsetHeight', { value: 100 })
    Object.defineProperty(anchorRow.querySelector('.chat-contents'), 'offsetTop', {
      // Vue retains this row and moves it down by one page when the earlier messages arrive.
      get: () => (anchorRow.previousElementSibling ? 2000 : 0)
    })
    await history(
      socket,
      Array.from({ length: 50 }, (_, index) => message(index + 3))
    )
    expect(timeline.element.scrollTop).toBe(2070)
    await timeline.trigger('scroll')
    expect(socket.sent).toHaveLength(2)

    await scrollTo(80)
    expect(socket.sent[2]).toMatchObject({ type: 'GetChatState', data: { atomic_message_id: 2 } })
    await history(socket, [message(2), message(1)])
    expect(wrapper.findAll('.chat-message')).toHaveLength(102)
    expect(wrapper.get('.chat-message').attributes('data-message-id')).toBe('general-1')
    await scrollTo(60)
    expect(socket.sent).toHaveLength(3)
  })

  it('keeps composer focus and the draft on rejection, then clears the draft on acknowledgement', async () => {
    const socket = await start(document.body)
    socket.open()
    await flushPromises()
    await history(socket, [])
    const textarea = wrapper.get<HTMLTextAreaElement>('textarea')
    Object.defineProperty(textarea.element, 'scrollHeight', {
      get: () => (textarea.element.value.length > 15 ? 64 : 32)
    })
    textarea.element.focus()
    await textarea.setValue('A long message that wraps onto a second line')
    expect(textarea.element.style.height).toBe('64px')
    await textarea.setValue('')
    expect(textarea.element.style.height).toBe('')
    expect(textarea.element.rows).toBe(1)
    await textarea.setValue('First line\nSecond line')
    expect(textarea.element.style.height).toBe('64px')
    await textarea.trigger('keydown', { key: 'Enter', shiftKey: true })
    expect(socket.sent).toHaveLength(1)
    await textarea.trigger('keydown', { key: 'Enter' })
    expect(document.activeElement).toBe(textarea.element)
    expect(textarea.element.readOnly).toBe(true)
    expect(socket.sent[1]).toEqual({
      type: 'CreateMessage',
      data: {
        channel_id: 'general',
        contents: 'First line\nSecond line',
        reply_to: null
      }
    })
    socket.receive({ type: 'SendError', data: { status_code: 400, msg: 'Could not send' } })
    await flushPromises()
    expect(wrapper.get('[role="alert"]').text()).toBe('Could not send')
    expect(textarea.element.value).toBe('First line\nSecond line')
    await textarea.trigger('keydown', { key: 'Enter' })
    expect(document.activeElement).toBe(textarea.element)
    socket.receive({
      type: 'MessageCreated',
      data: { chat_channel_id: 'general', atomic_message_id: 1 }
    })
    await flushPromises()
    expect(textarea.element.value).toBe('')
    expect(textarea.element.style.height).toBe('')
    expect(textarea.element.readOnly).toBe(false)
    expect(document.activeElement).toBe(textarea.element)
    expect(wrapper.findAll('.chat-message')).toHaveLength(0)
    socket.receive({
      type: 'SendChatMessage',
      data: message(1, 'general', self, 'First line\nSecond line')
    })
    await flushPromises()
    expect(wrapper.findAll('.chat-message')).toHaveLength(1)
  })

  it('preserves an unconfirmed draft on disconnect and refreshes history on a new connection', async () => {
    const socket = await start()
    socket.open()
    await flushPromises()
    await history(socket, [message(1)])
    await wrapper.get('textarea').setValue('Unconfirmed')
    await wrapper.get('.message-input').trigger('submit')
    socket.close()
    await flushPromises()
    expect(wrapper.get('[role="alert"]').text()).toContain('Delivery could not be confirmed')
    await click('Reconnect')
    const newSocket = TestSocket.instances[1]
    newSocket.open()
    await flushPromises()
    socket.receive({
      type: 'MessageCreated',
      data: { chat_channel_id: 'general', atomic_message_id: 2 }
    })
    await history(newSocket, [message(1), message(2)])
    expect(newSocket.sent).toHaveLength(1)
    expect(newSocket.sent[0]).toMatchObject({
      type: 'GetChatState',
      data: { channel_id: 'general' }
    })
    expect(wrapper.get<HTMLTextAreaElement>('textarea').element.value).toBe('Unconfirmed')
    expect(wrapper.findAll('.chat-message')).toHaveLength(2)
    wrapper.unmount()
    expect(newSocket.readyState).toBe(3)
  })
})
