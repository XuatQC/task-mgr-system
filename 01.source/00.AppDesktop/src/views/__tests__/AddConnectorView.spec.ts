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

  it('step 2: Backlog test saves config+secret then calls test_connection_cmd', async () => {
    const w = mountWizard()
    await w.find('[data-test=field-space_url]').setValue('https://acme.backlog.com')
    await w.find('[data-test=field-api_token]').setValue('bl-secret')
    await w.find('[data-test=test-conn]').trigger('click')
    await flushPromises()

    const saveCall = invoke.mock.calls.find((c) => c[0] === 'save_source_config_cmd')
    expect(saveCall).toBeTruthy()
    const args = saveCall![1] as { source: string; secret: string | null; configJson: string }
    expect(args.source).toBe('backlog')
    expect(args.secret).toBe('bl-secret')
    expect(JSON.parse(args.configJson).space_url).toBe('https://acme.backlog.com')

    expect(invoke.mock.calls.some((c) => c[0] === 'test_connection_cmd' && (c[1] as any).source === 'backlog')).toBe(true)
    expect(w.find('[data-test=conn-ok]').exists()).toBe(true)
  })

  it('step 2: a failing test surfaces the error and does not show ok', async () => {
    invoke.mockImplementation((cmd: string, _a?: unknown) => {
      if (cmd === 'test_connection_cmd') return Promise.reject('unauthorized')
      return Promise.resolve(defaultInvoke(cmd))
    })
    const w = mountWizard()
    await w.find('[data-test=field-space_url]').setValue('https://acme.backlog.com')
    await w.find('[data-test=field-api_token]').setValue('bad')
    await w.find('[data-test=test-conn]').trigger('click')
    await flushPromises()
    expect(w.find('[data-test=conn-ok]').exists()).toBe(false)
    expect(w.find('[data-test=conn-error]').text()).toContain('unauthorized')
  })

  it('step 2: a Locked error routes to /unlock', async () => {
    invoke.mockImplementation((cmd: string) => {
      if (cmd === 'save_source_config_cmd') return Promise.reject('locked: master password required')
      return Promise.resolve(defaultInvoke(cmd))
    })
    const w = mountWizard()
    await w.find('[data-test=field-space_url]').setValue('https://acme.backlog.com')
    await w.find('[data-test=field-api_token]').setValue('x')
    await w.find('[data-test=test-conn]').trigger('click')
    await flushPromises()
    expect(push).toHaveBeenCalledWith('/unlock')
  })

  it('step 2: GitHub test sends config {poll_minutes} + secret=token', async () => {
    const w = mountWizard()
    await w.find('[data-test=src-github]').trigger('click')
    await w.find('[data-test=field-github_token]').setValue('gh-token')
    await w.find('[data-test=test-conn]').trigger('click')
    await flushPromises()
    const saveCall = invoke.mock.calls.find((c) => c[0] === 'save_source_config_cmd')!
    const args = saveCall[1] as { source: string; secret: string | null; configJson: string }
    expect(args.source).toBe('github')
    expect(args.secret).toBe('gh-token')
    const cfg = JSON.parse(args.configJson)
    expect(cfg.poll_minutes).toBe(5)
    expect(cfg.space_url).toBeUndefined()
  })

  it('step 2: Next is disabled until the connection test succeeds', async () => {
    const w = mountWizard()
    await w.find('[data-test=next]').trigger('click') // 1 -> 2
    expect(w.find('[data-test=next]').attributes('disabled')).toBeDefined()
    await w.find('[data-test=field-space_url]').setValue('https://acme.backlog.com')
    await w.find('[data-test=field-api_token]').setValue('ok')
    await w.find('[data-test=test-conn]').trigger('click')
    await flushPromises()
    expect(w.find('[data-test=next]').attributes('disabled')).toBeUndefined()
  })
})
