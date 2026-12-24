import { useEffect, useState } from 'react'
import * as api from './api'
import type { FilterFacets, TagListEntry } from './types'

/** Filter facets and tag counts refreshed after library mutations. */
export function useFacets(refreshKey: number) {
  const [facets, setFacets] = useState<FilterFacets | null>(null)
  const [tags, setTags] = useState<TagListEntry[]>([])

  useEffect(() => {
    let cancelled = false
    Promise.all([api.getFilterFacets(), api.listTags()])
      .then(([nextFacets, nextTags]) => {
        if (!cancelled) {
          setFacets(nextFacets)
          setTags(nextTags)
        }
      })
      .catch(() => {
        // Keep the last known options; action errors are surfaced by their own dialogs.
      })
    return () => {
      cancelled = true
    }
  }, [refreshKey])

  return { facets, tags }
}
