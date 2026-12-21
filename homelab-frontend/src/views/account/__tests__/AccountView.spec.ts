import axios from 'axios'
import { createPinia } from 'pinia'
import { flushPromises, mount } from '@vue/test-utils'
import { expect, it, vi } from 'vitest'
import { globalState } from '@/stores/store'
import AccountView from '../AccountView.vue'

it('updates just the nickname and displays the value returned by the server', async () => {
  const originalUser = globalState.currentUser
  const user = { id: 'user-1', username: 'Alex', nickname: 'Alex' }
  globalState.setCurrentUser(user)
  const put = vi.spyOn(axios, 'put').mockResolvedValue({
    data: { ...user, nickname: 'Lex' }
  })
  const wrapper = mount(AccountView, { global: { plugins: [createPinia()] } })

  try {
    await wrapper.get('#account-nickname').setValue(' Lex ')
    await wrapper.get('button').trigger('click')
    await flushPromises()

    expect(put).toHaveBeenCalledWith('/users/me', { nickname: 'Lex' })
    expect(globalState.currentUser?.nickname).toBe('Lex')
    expect(wrapper.text()).toContain('Nickname: Lex')
  } finally {
    wrapper.unmount()
    put.mockRestore()
    globalState.currentUser = originalUser
  }
})
