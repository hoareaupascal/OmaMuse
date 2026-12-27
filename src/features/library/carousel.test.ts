import { describe, expect, it } from 'vitest'
import { moveItem, wrapIndex } from './carousel'

describe('carousel helpers', () => {
  it('wraps set carousel navigation in both directions', () => {
    expect(wrapIndex(0, 1, 4)).toBe(1)
    expect(wrapIndex(3, 1, 4)).toBe(0)
    expect(wrapIndex(0, -1, 4)).toBe(3)
    expect(wrapIndex(2, -3, 4)).toBe(3)
    expect(wrapIndex(0, 1, 0)).toBe(0)
  })

  it('moves items for set reordering without leaving bounds', () => {
    expect(moveItem(['a', 'b', 'c'], 0, 1)).toEqual(['b', 'a', 'c'])
    expect(moveItem(['a', 'b', 'c'], 2, -1)).toEqual(['a', 'c', 'b'])
    expect(moveItem(['a', 'b', 'c'], 0, -1)).toBeNull()
    expect(moveItem(['a', 'b', 'c'], 2, 1)).toBeNull()
  })
})
