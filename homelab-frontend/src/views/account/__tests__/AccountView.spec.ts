import axios from 'axios'
import { createPinia } from 'pinia'
import { flushPromises, mount } from '@vue/test-utils'
import { expect, it, vi } from 'vitest'
import { globalState } from '@/stores/store'
import AccountView from '../AccountView.vue'
import { stubDialogs } from '@/components/shared/__tests__/dialog_helpers'

it('updates just the nickname and displays the value returned by the server', async () => {
  const restoreDialogs = stubDialogs()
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
    expect(put).not.toHaveBeenCalled()
    expect(wrapper.get('dialog').text()).toContain(
      "Are you sure you want to update Account 'Alex'?"
    )
    await wrapper.get('dialog button[type="button"]').trigger('click')
    expect(wrapper.get<HTMLInputElement>('#account-nickname').element.value).toBe(' Lex ')
    expect(put).not.toHaveBeenCalled()

    await wrapper.get('.account-settings > button').trigger('click')
    await wrapper.get('dialog').trigger('cancel')
    expect(put).not.toHaveBeenCalled()
    await wrapper.get('.account-settings > button').trigger('click')
    await wrapper.get('dialog form').trigger('submit')
    await flushPromises()

    expect(put).toHaveBeenCalledWith('/users/me', { nickname: 'Lex' })
    expect(globalState.currentUser?.nickname).toBe('Lex')
    expect(wrapper.text()).toContain('Nickname: Lex')
  } finally {
    wrapper.unmount()
    restoreDialogs()
    put.mockRestore()
    globalState.currentUser = originalUser
  }
})
