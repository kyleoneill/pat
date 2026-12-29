export default [
  {
    path: '/reminders',
    meta: { sidebar: { label: 'Reminders', order: 1 } },
    children: [
      {
        path: '', component: () => import('../views/reminders/RemindersView.vue')
      },
      {
        path: 'new',
        name: 'create-reminder',
        meta: { sidebar: { label: 'Create Reminder', order: 0 } },
        component: () => import('../views/reminders/CreateReminderView.vue')
      },
      {
        path: 'category/new',
        name: 'create-reminder-category',
        meta: { sidebar: { label: 'Create Category', order: 1 } },
        component: () => import('../views/reminders/CreateReminderCategoryView.vue')
      },
    ]
  },
]
