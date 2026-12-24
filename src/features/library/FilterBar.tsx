import type {
  FilterFacets,
  GallerySort,
  LibraryFilterState,
  TagListEntry
} from './types'

interface FilterBarProps {
  filters: LibraryFilterState
  facets: FilterFacets | null
  tags: TagListEntry[]
  sort: GallerySort
  activeCount: number
  onChange: (patch: Partial<LibraryFilterState>) => void
  onSortChange: (sort: GallerySort) => void
  onClear: () => void
}

const TONES = ['dark', 'light', 'mixed', 'unknown']

function withCurrent(options: string[], current: string | null): string[] {
  if (current && !options.includes(current)) return [current, ...options]
  return options
}

export function FilterBar({
  filters,
  facets,
  tags,
  sort,
  activeCount,
  onChange,
  onSortChange,
  onClear
}: FilterBarProps) {
  const formats = withCurrent(facets?.formats ?? [], filters.format)
  const colors = withCurrent(facets?.dominantColors ?? [], filters.dominantColor)
  const themes = withCurrent(facets?.visualThemes ?? [], filters.visualTheme)
  const schemes = withCurrent(facets?.designSchemes ?? [], filters.designScheme)
  const tagOptions = withCurrent(
    tags.map(tag => tag.id),
    filters.tagId
  )

  return (
    <div className="subbar" role="group" aria-label="Search filters and sorting">
      <div className="subbar-left">
        <select
          className="filter-select"
          aria-label="Filter by resolution"
          title="Filter by resolution"
          value={filters.minLongEdge ?? ''}
          onChange={event =>
            onChange({ minLongEdge: event.target.value ? Number(event.target.value) : null })
          }
        >
          <option value="">Resolution: all</option>
          <option value="3840">Resolution: ≥ 4K</option>
          <option value="1920">Resolution: ≥ 1080p</option>
          <option value="1280">Resolution: ≥ 720p</option>
        </select>

        <select
          className="filter-select"
          aria-label="Filter by format"
          title="Filter by format"
          value={filters.format ?? ''}
          onChange={event => onChange({ format: event.target.value || null })}
        >
          <option value="">Format: all</option>
          {formats.map(format => (
            <option key={format} value={format}>
              {format}
            </option>
          ))}
        </select>

        <select
          className="filter-select"
          aria-label="Filter by tone"
          title="Filter by tone"
          value={filters.tone ?? ''}
          onChange={event => onChange({ tone: event.target.value || null })}
        >
          <option value="">Tone: all</option>
          {withCurrent(TONES, filters.tone).map(tone => (
            <option key={tone} value={tone}>
              {tone}
            </option>
          ))}
        </select>

        <select
          className="filter-select"
          aria-label="Filter by dominant color"
          title="Filter by dominant color"
          value={filters.dominantColor ?? ''}
          onChange={event => onChange({ dominantColor: event.target.value || null })}
        >
          <option value="">Color: all</option>
          {colors.map(color => (
            <option key={color} value={color}>
              {color.toUpperCase()}
            </option>
          ))}
        </select>

        <select
          className="filter-select"
          aria-label="Filter by visual theme"
          title="Filter by visual theme"
          value={filters.visualTheme ?? ''}
          onChange={event => onChange({ visualTheme: event.target.value || null })}
        >
          <option value="">Theme: all</option>
          {themes.map(theme => (
            <option key={theme} value={theme}>
              {theme}
            </option>
          ))}
        </select>

        <select
          className="filter-select"
          aria-label="Filter by design scheme"
          title="Filter by design scheme"
          value={filters.designScheme ?? ''}
          onChange={event => onChange({ designScheme: event.target.value || null })}
        >
          <option value="">Scheme: all</option>
          {schemes.map(scheme => (
            <option key={scheme} value={scheme}>
              {scheme}
            </option>
          ))}
        </select>

        <select
          className="filter-select"
          aria-label="Filter by tag"
          title="Filter by tag"
          value={filters.tagId ?? ''}
          onChange={event => onChange({ tagId: event.target.value || null })}
        >
          <option value="">Tag: all</option>
          {tagOptions.map(tagId => {
            const tag = tags.find(candidate => candidate.id === tagId)
            return (
              <option key={tagId} value={tagId}>
                {tag ? tag.name : tagId}
              </option>
            )
          })}
        </select>
      </div>

      <div className="subbar-right">
        {activeCount > 0 ? (
          <button type="button" className="clear-filters" onClick={onClear}>
            Clear filters
          </button>
        ) : null}
        <select
          className="filter-select"
          aria-label="Sort images"
          title="Sort images"
          value={sort}
          onChange={event => onSortChange(event.target.value as GallerySort)}
        >
          <option value="recent">Sort: recent</option>
          <option value="modified">Sort: modified</option>
          <option value="filename">Sort: filename</option>
          <option value="dimensions">Sort: dimensions</option>
          <option value="size">Sort: size</option>
        </select>
      </div>
    </div>
  )
}
