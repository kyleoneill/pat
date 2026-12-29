import { createRouter, createWebHistory } from 'vue-router';
import HomeView from '../views/HomeView.vue';
import remindersRoutes from './reminders_routes';
import gamesRoutes from './games_routes';
import chatRoutes from './chat_routes';
import healthRoutes from './health_routes';

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes: [
    {
      path: '/',
      name: 'home',
      meta: { sidebar: { label: 'Home', order: 0 } },
      component: HomeView
    },
    {
      path: '/my_account',
      name: 'my-account',
      meta: { sidebar: { label: 'My Account', order: 0, section: 'account' } },
      // component is lazy-loaded when the route is visited.
      component: () => import('../views/account/AccountView.vue')
    }, 
    ...remindersRoutes,
    ...gamesRoutes,
    ...chatRoutes,
    ...healthRoutes,
  ]
})

export default router
