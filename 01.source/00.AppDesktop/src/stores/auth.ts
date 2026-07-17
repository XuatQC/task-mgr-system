import { defineStore } from 'pinia'
import { isInitialized, isUnlocked, setupPassword, unlock } from '../api/auth'

interface AuthState {
  initialized: boolean
  unlocked: boolean
}

export const useAuthStore = defineStore('auth', {
  state: (): AuthState => ({
    initialized: false,
    unlocked: false,
  }),
  actions: {
    async checkState() {
      const [initialized, unlocked] = await Promise.all([
        isInitialized(),
        isUnlocked(),
      ])
      this.initialized = initialized
      this.unlocked = unlocked
    },
    async doSetup(pw: string) {
      await setupPassword(pw)
      this.unlocked = true
      this.initialized = true
    },
    async doUnlock(pw: string) {
      await unlock(pw)
      this.unlocked = true
    },
  },
})
