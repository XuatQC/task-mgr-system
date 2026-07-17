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

  it('step 2: a non-locked save failure surfaces the error (not swallowed)', async () => {
    invoke.mockImplementation((cmd: string) => {
      if (cmd === 'save_source_config_cmd') return Promise.reject('disk full')
      return Promise.resolve(defaultInvoke(cmd))
    })
    const w = mountWizard()
    await w.find('[data-test=field-space_url]').setValue('https://acme.backlog.com')
    await w.find('[data-test=field-api_token]').setValue('x')
    await w.find('[data-test=test-conn]').trigger('click')
    await flushPromises()
    // save failed before test ran, so test_connection_cmd never fired...
    expect(invoke.mock.calls.some((c) => c[0] === 'test_connection_cmd')).toBe(false)
    // ...but the failure is shown, not silently swallowed, and Next stays gated.
    expect(w.find('[data-test=conn-error]').text()).toContain('disk full')
    expect(push).not.toHaveBeenCalled()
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

  async function advanceToStep5(w: ReturnType<typeof mountWizard>) {
    // step 1 -> 2
    await w.find('[data-test=next]').trigger('click')
    await w.find('[data-test=field-space_url]').setValue('https://acme.backlog.com')
    await w.find('[data-test=field-api_token]').setValue('ok')
    await w.find('[data-test=test-conn]').trigger('click')
    await flushPromises()
    await w.find('[data-test=next]').trigger('click') // 2 -> 3
    await w.find('[data-test=next]').trigger('click') // 3 -> 4
    await w.find('[data-test=next]').trigger('click') // 4 -> 5 (triggers startSync)
    await flushPromises()
  }

  it('step 5: commits enabled config, runs sync_now_cmd, reads status, shows done', async () => {
    invoke.mockImplementation((cmd: string) => {
      if (cmd === 'get_sync_status_cmd')
        return Promise.resolve([{ source: 'backlog', enabled: true, last_synced_at: '2026-07-16T09:00:00Z', last_error: null }])
      return Promise.resolve(defaultInvoke(cmd))
    })
    const w = mountWizard()
    await advanceToStep5(w)

    // Final commit is enabled=true.
    const enabledSave = invoke.mock.calls
      .filter((c) => c[0] === 'save_source_config_cmd')
      .map((c) => c[1] as { enabled: boolean })
      .some((a) => a.enabled === true)
    expect(enabledSave).toBe(true)
    expect(invoke.mock.calls.some((c) => c[0] === 'sync_now_cmd')).toBe(true)
    expect(w.find('[data-test=sync-done]').exists()).toBe(true)

    await w.find('[data-test=finish]').trigger('click')
    await flushPromises()
    expect(push).toHaveBeenCalledWith('/connectors')
  })

  it('step 5: surfaces last_error from status without navigating', async () => {
    invoke.mockImplementation((cmd: string) => {
      if (cmd === 'get_sync_status_cmd')
        return Promise.resolve([{ source: 'backlog', enabled: true, last_synced_at: null, last_error: 'rate limited' }])
      return Promise.resolve(defaultInvoke(cmd))
    })
    const w = mountWizard()
    await advanceToStep5(w)
    expect(w.find('[data-test=sync-error]').text()).toContain('rate limited')
    expect(w.find('[data-test=finish]').exists()).toBe(false)
  })

  it('step 5: a Locked error during sync routes to /unlock', async () => {
    invoke.mockImplementation((cmd: string) => {
      if (cmd === 'sync_now_cmd') return Promise.reject('locked: master password required')
      return Promise.resolve(defaultInvoke(cmd))
    })
    const w = mountWizard()
    await advanceToStep5(w)
    expect(push).toHaveBeenCalledWith('/unlock')
  })

  it('google: connect button calls connect_google_cmd with client id/secret and unlocks Next', async () => {
    const w = mountWizard()
    await w.find('[data-test=src-google]').trigger('click')
    await w.find('[data-test=next]').trigger('click') // 1 -> 2
    await w.find('[data-test=field-client_id]').setValue('cid')
    await w.find('[data-test=field-client_secret]').setValue('csecret')
    await w.find('[data-test=connect-google]').trigger('click')
    await flushPromises()

    const call = invoke.mock.calls.find((c) => c[0] === 'connect_google_cmd')!
    expect(call[1]).toMatchObject({ clientId: 'cid', clientSecret: 'csecret' })
    // Google does not use test_connection_cmd.
    expect(invoke.mock.calls.some((c) => c[0] === 'test_connection_cmd')).toBe(false)
    // Next is now enabled (testResult set to 'ok').
    expect(w.find('[data-test=next]').attributes('disabled')).toBeUndefined()
  })

  it('google: step 5 final save sends secret=null (preserves OAuth token)', async () => {
    invoke.mockImplementation((cmd: string) => {
      if (cmd === 'get_sync_status_cmd')
        return Promise.resolve([{ source: 'google', enabled: true, last_synced_at: '2026-07-16T09:00:00Z', last_error: null }])
      return Promise.resolve(defaultInvoke(cmd))
    })
    const w = mountWizard()
    await w.find('[data-test=src-google]').trigger('click')
    await w.find('[data-test=next]').trigger('click') // 1 -> 2
    await w.find('[data-test=field-client_id]').setValue('cid')
    await w.find('[data-test=field-client_secret]').setValue('csecret')
    await w.find('[data-test=connect-google]').trigger('click')
    await flushPromises()
    await w.find('[data-test=next]').trigger('click') // 2 -> 3
    await w.find('[data-test=next]').trigger('click') // 3 -> 4
    await w.find('[data-test=next]').trigger('click') // 4 -> 5
    await flushPromises()

    const googleSave = invoke.mock.calls
      .filter((c) => c[0] === 'save_source_config_cmd')
      .map((c) => c[1] as { source: string; enabled: boolean; secret: string | null; configJson: string })
      .find((a) => a.source === 'google' && a.enabled === true)!
    expect(googleSave.secret).toBeNull()
    expect(JSON.parse(googleSave.configJson).client_id).toBe('cid')
  })

  it('google: a Locked error on connect routes to /unlock', async () => {
    invoke.mockImplementation((cmd: string) => {
      if (cmd === 'connect_google_cmd') return Promise.reject('locked: master password required')
      return Promise.resolve(defaultInvoke(cmd))
    })
    const w = mountWizard()
    await w.find('[data-test=src-google]').trigger('click')
    await w.find('[data-test=next]').trigger('click')
    await w.find('[data-test=field-client_id]').setValue('cid')
    await w.find('[data-test=field-client_secret]').setValue('csecret')
    await w.find('[data-test=connect-google]').trigger('click')
    await flushPromises()
    expect(push).toHaveBeenCalledWith('/unlock')
  })
})
