import { describe, it, expect } from 'vitest'
import ja from '../ja'
import vi from '../vi'

function keys(o: any, p = ''): string[] {
  return Object.entries(o).flatMap(([k, v]) =>
    typeof v === 'object' ? keys(v, `${p}${k}.`) : [`${p}${k}`],
  )
}

describe('i18n parity', () => {
  it('ja và vi có cùng tập key', () => {
    expect(keys(ja).sort()).toEqual(keys(vi).sort())
  })
})
