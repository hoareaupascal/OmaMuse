import { renderToStaticMarkup } from 'react-dom/server'
import { describe, expect, it } from 'vitest'
import { FilterBar } from './FilterBar'
import { EMPTY_LIBRARY_FILTERS, type FilterFacets, type TagListEntry } from './types'

const facets: FilterFacets = {
  formats: ['GIF', 'JPEG', 'PNG', 'WEBP'],
  tones: ['dark', 'light', 'mixed'],
  dominantColors: ['#0e1720', '#f59e0b'],
  visualThemes: ['Nature', 'UI'],
  designSchemes: ['Nord', 'Warm']
}

const tags: TagListEntry[] = [
  { id: 'tag-1', name: 'Minimal', imageCount: 2 },
  { id: 'tag-2', name: 'Warm', imageCount: 1 }
]

describe('FilterBar', () => {
  it('renders filter and sort options from facets and tags', () => {
    const markup = renderToStaticMarkup(
      <FilterBar
        filters={EMPTY_LIBRARY_FILTERS}
        facets={facets}
        tags={tags}
        sort="recent"
        activeCount={0}
        onChange={() => {}}
        onSortChange={() => {}}
        onClear={() => {}}
      />
    )
    expect(markup).toContain('Resolution: all')
    expect(markup).toContain('Resolution: ≥ 4K')
    expect(markup).toContain('Resolution: ≥ 1080p')
    expect(markup).toContain('Resolution: ≥ 720p')
    expect(markup).toContain('>PNG<')
    expect(markup).toContain('>#F59E0B<')
    expect(markup).toContain('>Nature<')
    expect(markup).toContain('>Nord<')
    expect(markup).toContain('>Minimal<')
    expect(markup).toContain('Sort: recent')
    expect(markup).toContain('Sort: filename')
    expect(markup).not.toContain('Clear filters')
  })

  it('reflects active filters and shows Clear filters', () => {
    const markup = renderToStaticMarkup(
      <FilterBar
        filters={{
          ...EMPTY_LIBRARY_FILTERS,
          format: 'PNG',
          tone: 'dark',
          dominantColor: '#0e1720',
          visualTheme: 'Custom Theme',
          tagId: 'tag-1'
        }}
        facets={facets}
        tags={tags}
        sort="size"
        activeCount={5}
        onChange={() => {}}
        onSortChange={() => {}}
        onClear={() => {}}
      />
    )
    expect(markup).toContain('Clear filters')
    expect(markup).toContain('value="PNG" selected=""')
    expect(markup).toContain('>Custom Theme<') // current value preserved when missing from facets
    expect(markup).toContain('value="tag-1" selected=""')
    expect(markup).toContain('value="size" selected=""')
  })
})
