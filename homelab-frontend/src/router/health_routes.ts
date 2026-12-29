export default [
  {
    path: '/health',
    name: 'health',
    meta: { sidebar: { label: 'Health', order: 4 } },
    component: () => import('../views/health/HealthView.vue')
  }
]
