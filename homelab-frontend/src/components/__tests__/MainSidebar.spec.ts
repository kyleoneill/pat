import { expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import MainSidebar from '../MainSidebar.vue'
import applicationRouter from '@/router'

it('always shows sub-pages for the active feature, including while visiting a sub-page', async () => {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: applicationRouter.options.routes
  })
  await router.push('/reminders')
  const sidebar = mount(MainSidebar, { global: { plugins: [router] } })
  try {
    expect(sidebar.findAll('nav > ul > li > a').map((link) => link.text())).toEqual([
      'Home',
      'Reminders',
      'Connections',
      'Chat',
      'Health',
      'My Account',
      'Logout'
    ])
    expect(sidebar.findAll('.submenu')).toHaveLength(1)
    expect(sidebar.find('button').exists()).toBe(false)
    expect(sidebar.get('.submenu').text()).toContain('Create Reminder')
    expect(sidebar.get('.submenu').text()).toContain('Create Category')
    await sidebar.get('a[href="/reminders/new"]').trigger('click')
    await flushPromises()
    await vi.waitFor(() => expect(router.currentRoute.value.path).toBe('/reminders/new'))
    expect(sidebar.get('.submenu').text()).toContain('Create Category')

    await router.push('/chat')
    await flushPromises()
    expect(sidebar.findAll('.submenu')).toHaveLength(1)
    expect(sidebar.find('a[href="/reminders/new"]').exists()).toBe(false)
    expect(sidebar.get('.submenu').text()).toContain('Create Channel')
    expect(sidebar.get('.submenu').text()).toContain('Manage channels')
    await sidebar.get('a[href="/chat/channels/manage"]').trigger('click')
    await flushPromises()
    await vi.waitFor(() => expect(router.currentRoute.value.path).toBe('/chat/channels/manage'))
    expect(sidebar.get('.submenu').text()).toContain('Create Channel')
    await router.push('/games/connections/play/example')
    await flushPromises()
    expect(sidebar.get('.submenu a').attributes('href')).toBe('/games/connections/new')
    expect(sidebar.get('.submenu').text()).toBe('Create Connections')
    await router.push('/health')
    await flushPromises()
    expect(sidebar.find('.submenu').exists()).toBe(false)
  } finally {
    sidebar.unmount()
  }
})

it('derives parent and child URLs from the route definitions', async () => {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: applicationRouter.options.routes.map((route) =>
      route.path === '/chat' ? { ...route, path: '/messages' } : route
    )
  })
  await router.push('/messages/channels/manage')
  const sidebar = mount(MainSidebar, { global: { plugins: [router] } })
  try {
    expect(sidebar.get('a.active-feature').attributes('href')).toBe('/messages')
    expect(sidebar.get('a[href="/messages/channels/new"]').text()).toBe('Create Channel')
    expect(sidebar.get('a[href="/messages/channels/manage"]').text()).toBe('Manage channels')
    expect(sidebar.find('a[href="/chat"]').exists()).toBe(false)
  } finally {
    sidebar.unmount()
  }
})
