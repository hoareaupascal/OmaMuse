import { renderToStaticMarkup } from 'react-dom/server'
import { describe, expect, it } from 'vitest'
import { ImageCard } from './ImageCard'
import type { GalleryImage } from './types'

const single: GalleryImage = {
  kind: 'image',
  id: '11111111-1111-1111-1111-111111111111',
  coverImageId: '11111111-1111-1111-1111-111111111111',
  imageCount: 1,
  collectionId: 'collection-1',
  folderId: null,
  filename: 'sunset.png',
  title: null,
  width: 1200,
  height: 800,
  aspectRatio: 1.5,
  isFavorite: false,
  tone: 'dark',
  dominantColor: '#0e1720',
  createdAt: '2024-01-01T00:00:00.000Z',
  updatedAt: '2024-01-01T00:00:00.000Z'
}

const set: GalleryImage = {
  ...single,
  kind: 'set',
  id: '22222222-2222-2222-2222-222222222222',
  coverImageId: '11111111-1111-1111-1111-111111111111',
  imageCount: 4,
  title: 'Living Room Set',
  filename: 'cover.png'
}

const noop = () => {}

describe('ImageCard', () => {
  it('keeps single image cards free of set badges', () => {
    const markup = renderToStaticMarkup(
      <ImageCard
        image={single}
        selected={false}
        onSelect={noop}
        onToggleFavorite={noop}
        onMenu={noop}
      />
    )
    expect(markup).toContain('sunset.png')
    expect(markup).toContain('1200×800')
    expect(markup).not.toContain('card-set-badge')
    expect(markup).toContain(
      'omamuse://localhost/thumb/11111111-1111-1111-1111-111111111111'
    )
  })

  it('renders a set as one card with cover image, stacked badge and count', () => {
    const markup = renderToStaticMarkup(
      <ImageCard
        image={set}
        selected={false}
        onSelect={noop}
        onToggleFavorite={noop}
        onMenu={noop}
      />
    )
    expect(markup).toContain('Living Room Set')
    expect(markup).toContain('4 images')
    expect(markup).toContain('card-set-badge')
    expect(markup).toContain('data-kind="set"')
    expect(markup).toContain('data-image-id="22222222-2222-2222-2222-222222222222"')
    // Cover thumbnail uses the cover image ID, not the set ID.
    expect(markup).toContain(
      'omamuse://localhost/thumb/11111111-1111-1111-1111-111111111111'
    )
    expect(markup).not.toContain('omamuse://localhost/thumb/22222222-2222-2222-2222-222222222222')
  })
})
