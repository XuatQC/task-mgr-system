import { describe, it, expect } from 'vitest'
import { originalBase, assembleTitle, descriptionSource } from '../translation'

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

describe('descriptionSource', () => {
  it('returns the whole description when there is no "==" line', () => {
    expect(descriptionSource('日本語のみ\n二行目')).toBe('日本語のみ\n二行目')
  })
  it('keeps only the part above a standalone "==" line', () => {
    expect(descriptionSource('日本語\n本文\n==\nBản dịch tiếng Việt')).toBe('日本語\n本文')
  })
  it('ignores "==" that is part of other text', () => {
    expect(descriptionSource('a == b\nc')).toBe('a == b\nc')
  })
  it('trims surrounding whitespace', () => {
    expect(descriptionSource('  JP  \n==\nVI')).toBe('JP')
  })
})
