export default [
  {
    path: '/reminders',
    children: [
      {
        path: '', component: () => import('../views/reminders/RemindersView.vue')
      },
      {
        path: 'new',
        name: 'create-reminder',
        component: () => import('../views/reminders/CreateReminderView.vue')
      },
      {
        path: 'category/new',
        name: 'create-reminder-category',
        component: () => import('../views/reminders/CreateReminderCategoryView.vue')
      },
    ]
  },
]
