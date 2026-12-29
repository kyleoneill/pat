import axios from 'axios'
import { createPinia } from 'pinia'
import { flushPromises, mount } from '@vue/test-utils'
import { expect, it, vi } from 'vitest'
import { stubDialogs } from '@/components/shared/__tests__/dialog_helpers'
import RemindersView from '../RemindersView.vue'

it('only deletes a reminder after confirmation and retains it after a failed request', async () => {
  const restoreDialogs = stubDialogs()
  const get = vi
    .spyOn(axios, 'get')
    .mockResolvedValueOnce({ data: [] })
    .mockResolvedValueOnce({
      data: [
        {
          _id: 'reminder-1',
          user_id: 'user-1',
          name: 'foo',
          categories: [],
          description: 'A reminder',
          date_time: 1700000000,
          priority: 'Low'
        }
      ]
    })
  const remove = vi
    .spyOn(axios, 'delete')
    .mockRejectedValueOnce(new Error('Offline'))
    .mockResolvedValueOnce({ data: null })
  const wrapper = mount(RemindersView, { global: { plugins: [createPinia()] } })
  try {
    await flushPromises()
    await wrapper.get('.delete-button').trigger('click')
    expect(wrapper.get('dialog').text()).toContain(
      "Are you sure you want to delete Reminder 'foo'?"
    )
    expect(remove).not.toHaveBeenCalled()
    await wrapper.get('dialog button[type="button"]').trigger('click')
    expect(remove).not.toHaveBeenCalled()
    expect(wrapper.get('.card-name').text()).toBe('foo')

    await wrapper.get('.delete-button').trigger('click')
    await wrapper.get('dialog form').trigger('submit')
    await flushPromises()
    expect(remove).toHaveBeenCalledWith('/reminders/reminder-1')
    expect(wrapper.get('.card-name').text()).toBe('foo')
    await wrapper.get('.delete-button').trigger('click')
    await wrapper.get('dialog form').trigger('submit')
    await flushPromises()
    expect(remove).toHaveBeenCalledTimes(2)
    expect(wrapper.find('.reminder-card').exists()).toBe(false)
  } finally {
    wrapper.unmount()
    restoreDialogs()
    get.mockRestore()
    remove.mockRestore()
  }
})
