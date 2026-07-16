import { describe, it, expect } from 'vitest'
import { originalBase, assembleTitle } from '../translation'

describe('title translation helpers', () => {
  it('originalBase is the whole title when there is no slash', () => {
    expect(originalBase('ログイン')).toBe('ログイン')
  })
  it('originalBase is the text before the first slash', () => {
    expect(originalBase('ログイン / cũ')).toBe('ログイン')
  })
  it('originalBase trims surrounding spaces', () => {
    expect(originalBase('  A / B / C ')).toBe('A')
  })
  it('assembleTitle joins base and translation', () => {
    expect(assembleTitle('ログイン', 'Đăng nhập')).toBe('ログイン / Đăng nhập')
  })
  it('assembleTitle re-translating replaces the old translation', () => {
    expect(assembleTitle('ログイン / cũ', 'mới')).toBe('ログイン / mới')
  })
})
