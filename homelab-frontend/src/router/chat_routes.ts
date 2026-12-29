export default [
  {
    path: '/chat',
    meta: { sidebar: { label: 'Chat', order: 3 } },
    component: () => import('../views/chat/ChatLayout.vue'),
    children: [
      {
        path: '',
        name: 'chat-home',
        component: () => import('../views/chat/ChatView.vue')
      },
      {
        path: 'channels/new',
        name: 'chat-create-channel',
        meta: { sidebar: { label: 'Create Channel', order: 0 } },
        component: () => import('../views/chat/CreateChannelView.vue')
      },
      {
        path: 'channels/manage',
        name: 'chat-manage-channels',
        meta: { sidebar: { label: 'Manage channels', order: 1 } },
        component: () => import('../views/chat/ManageChannelsView.vue')
      }
    ]
  }
]
