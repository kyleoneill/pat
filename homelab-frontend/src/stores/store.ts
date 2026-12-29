import type { ReturnUser } from '@/models/user_interfaces';

import { reactive } from 'vue';

interface State {
  token: string,
  setToken: (token: string) => void,
  currentUser: ReturnUser | null,
  setCurrentUser: (user: ReturnUser) => void,
}

export const globalState = reactive({
  token: '',
  setToken(new_token: string): void {
    this.token = new_token;
  },
  currentUser: null,
  setCurrentUser(user: ReturnUser): void {
    this.currentUser = user;
  },
} as State)
