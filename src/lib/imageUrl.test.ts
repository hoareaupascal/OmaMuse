import { describe, expect, it } from 'vitest'
import { imageUrl } from './imageUrl'

describe('imageUrl', () => {
  it('builds local omamuse protocol URLs for each variant', () => {
    const id = '11111111-1111-1111-1111-111111111111'
    expect(imageUrl(id)).toBe(`omamuse://localhost/thumb/${id}`)
    expect(imageUrl(id, 'thumb')).toBe(`omamuse://localhost/thumb/${id}`)
    expect(imageUrl(id, 'preview')).toBe(`omamuse://localhost/preview/${id}`)
    expect(imageUrl(id, 'original')).toBe(`omamuse://localhost/original/${id}`)
  })

  it('percent-encodes ids', () => {
    expect(imageUrl('a/b c', 'thumb')).toBe('omamuse://localhost/thumb/a%2Fb%20c')
  })
})
