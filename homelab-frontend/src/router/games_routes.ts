export default [
  {
    path: '/games',
    children: [
      {
        path: 'connections',
        meta: { sidebar: { label: 'Connections', order: 2 } },
        children: [
          {
            path: '',
            name: 'view-connections-games',
            component: () => import('../views/games/ViewConnectionsGames.vue')
          },
          {
            path: 'new',
            name: 'create-connections-games',
            meta: { sidebar: { label: 'Create Connections', order: 0 } },
            component: () => import('../views/games/CreateConnectionsGame.vue')
          },
          {
            path: 'play/:gameSlug',
            name: 'play-connection-game',
            component: () => import('../views/games/PlayConnectionsGameView.vue')
          },
        ]
      }
    ]
  }
]
