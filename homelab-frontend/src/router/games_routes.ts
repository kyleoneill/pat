export default [
  {
    path: '/games',
    children: [
      {
        path: 'connections',
        children: [
          {
            path: '',
            name: 'view-connections-games',
            component: () => import('../views/games/ViewConnectionsGames.vue')
          },
          {
            path: 'new',
            name: 'create-connections-games',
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
