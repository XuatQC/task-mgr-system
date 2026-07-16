import { mount, flushPromises } from '@vue/test-utils'
import { describe, it, expect, vi, beforeEach } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'

const push = vi.fn()
vi.mock('vue-router', () => ({
  useRouter: () => ({ push }),
  RouterLink: { name: 'RouterLink', props: ['to'], template: '<a><slot /></a>' },
}))

// Command-level invoke mock: store → api → invoke is exercised for real.
const invoke = vi.fn()
vi.mock('@tauri-apps/api/core', () => ({ invoke: (...a: unknown[]) => invoke(...a) }))

// Default: every command resolves to a sensible empty value.
function defaultInvoke(cmd: string): unknown {
  switch (cmd) {
    case 'get_sync_status_cmd':
      return []
    case 'get_source_config_cmd':
      return null
    default:
      return undefined
  }
}

import AddConnectorView from '../AddConnectorView.vue'
import { i18n } from '../../test/i18n'

function mountWizard() {
  return mount(AddConnectorView, { global: { plugins: [i18n] } })
}

describe('AddConnectorView', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    push.mockReset()
    invoke.mockReset()
    invoke.mockImplementation((cmd: string) => Promise.resolve(defaultInvoke(cmd)))
  })

  it('renders step 1 with selectable Backlog / GitHub / Google tiles', () => {
    const w = mountWizard()
    expect(w.find('[data-test=src-backlog]').exists()).toBe(true)
    expect(w.find('[data-test=src-github]').exists()).toBe(true)
    expect(w.find('[data-test=src-google]').exists()).toBe(true)
    // Notion stays disabled / not selectable.
    expect(w.find('[data-test=src-notion].disabled').exists()).toBe(true)
  })
})
