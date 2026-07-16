import { defineStore } from 'pinia'
import {
  saveSourceConfig,
  getSourceConfig,
  testConnection,
  type SaveSourcePayload,
} from '../api/sources'
import { getSyncStatus, type SyncStatus } from '../api/sync'

export const SOURCES = ['backlog', 'github', 'google'] as const
export type SourceId = (typeof SOURCES)[number]

type TestResult = 'ok' | 'error' | null

interface SourcesState {
  /** Parsed config_json per source (non-secret fields only). */
  configs: Record<string, Record<string, unknown>>
  /** Whether a secret (API key / token) is already stored per source. */
  hasSecret: Record<string, boolean>
  /** Sync status rows from the backend. */
  status: SyncStatus[]
  /** Last connection-test result per source. */
  testResult: Record<string, TestResult>
  /** Last error message per source (from test/save). */
  errors: Record<string, string>
}

export const useSourcesStore = defineStore('sources', {
  state: (): SourcesState => ({
    configs: {},
    hasSecret: {},
    status: [],
    testResult: {},
    errors: {},
  }),
  getters: {
    statusFor(state): (source: string) => SyncStatus | undefined {
      return (source: string) => state.status.find((s) => s.source === source)
    },
  },
  actions: {
    async loadStatus() {
      try {
        this.status = await getSyncStatus()
      } catch {
        this.status = []
      }
    },
    async loadConfig(source: string) {
      try {
        const view = await getSourceConfig(source)
        this.configs[source] = view?.config_json ? JSON.parse(view.config_json) : {}
        this.hasSecret[source] = view?.has_secret ?? false
      } catch {
        this.configs[source] = {}
        this.hasSecret[source] = false
      }
    },
    async load() {
      await this.loadStatus()
      await Promise.all(SOURCES.map((s) => this.loadConfig(s)))
    },
    async save(payload: SaveSourcePayload) {
      this.errors[payload.source] = ''
      await saveSourceConfig(payload)
      await this.loadConfig(payload.source)
      await this.loadStatus()
    },
    async test(source: string) {
      this.testResult[source] = null
      this.errors[source] = ''
      try {
        await testConnection(source)
        this.testResult[source] = 'ok'
      } catch (e) {
        this.testResult[source] = 'error'
        this.errors[source] = String(e)
        throw e
      }
    },
  },
})
