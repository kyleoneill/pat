import axios, { type AxiosResponse } from 'axios'

import type { UserCredentials, ReturnUser } from '../models/user_interfaces'

interface UpdateUser {
  username?: string,
  password?: string,
  nickname?: string
}

export async function createUser(username: string, password: string): Promise<AxiosResponse<string, any>> {
  const data: UserCredentials = { username: username, password: password }
  return await axios.post("/users", data)
}

export async function authUser(username: string, password: string): Promise<AxiosResponse<string, any>> {
  const data: UserCredentials = { username: username, password: password }
  return await axios.post("/users/auth", data)
}

export async function getUserMe(): Promise<AxiosResponse<ReturnUser, any>> {
  return await axios.get("/users/me")
}

export async function updateUser(newUsername: string, newPassword: string, newNickname = ''): Promise<AxiosResponse<ReturnUser, any>> {
  const data: UpdateUser = {};
  if (newUsername !== '') {
    data.username = newUsername;
  }
  if (newPassword !== '') {
    data.password = newPassword;
  }
  if (newNickname.trim() !== '') {
    data.nickname = newNickname.trim();
  }
  return await axios.put("/users/me", data)
}
