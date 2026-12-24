import { useCallback, useEffect, useRef, useState } from 'react'
import * as api from './api'
import type { CollectionSummary, FolderSummary } from './types'

function errorMessage(caught: unknown): string {
  return caught instanceof Error ? caught.message : String(caught)
}

/** Collections, folder caches and expand/collapse state for the explorer. */
export function useExplorerData() {
  const [collections, setCollections] = useState<CollectionSummary[]>([])
  const [foldersByCollection, setFoldersByCollection] = useState<Record<string, FolderSummary[]>>({})
  const [expandedCollections, setExpandedCollections] = useState<Set<string>>(() => new Set())
  const [expandedFolders, setExpandedFolders] = useState<Set<string>>(() => new Set())
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)

  const foldersRef = useRef(foldersByCollection)
  foldersRef.current = foldersByCollection
  const expandedCollectionsRef = useRef(expandedCollections)
  expandedCollectionsRef.current = expandedCollections

  const refreshCollections = useCallback(async () => {
    try {
      const next = await api.listCollections()
      setCollections(next)
      setError(null)
      return next
    } catch (caught) {
      setError(errorMessage(caught))
      return null
    }
  }, [])

  const loadFolders = useCallback(async (collectionId: string) => {
    try {
      const next = await api.listFolders(collectionId)
      setFoldersByCollection(prev => ({ ...prev, [collectionId]: next }))
      return next
    } catch (caught) {
      setError(errorMessage(caught))
      return null
    }
  }, [])

  const refreshLoadedFolders = useCallback(async () => {
    const ids = Object.keys(foldersRef.current)
    await Promise.all(
      ids.map(async id => {
        try {
          const next = await api.listFolders(id)
          setFoldersByCollection(prev => ({ ...prev, [id]: next }))
        } catch (caught) {
          setError(errorMessage(caught))
        }
      })
    )
  }, [])

  const refreshAll = useCallback(async () => {
    await Promise.all([refreshCollections(), refreshLoadedFolders()])
  }, [refreshCollections, refreshLoadedFolders])

  useEffect(() => {
    let cancelled = false
    setLoading(true)
    api
      .listCollections()
      .then(next => {
        if (!cancelled) {
          setCollections(next)
          setError(null)
        }
      })
      .catch(caught => {
        if (!cancelled) setError(errorMessage(caught))
      })
      .finally(() => {
        if (!cancelled) setLoading(false)
      })
    return () => {
      cancelled = true
    }
  }, [])

  const expandCollection = useCallback(
    (collectionId: string, expand = true) => {
      setExpandedCollections(prev => {
        const next = new Set(prev)
        if (expand) next.add(collectionId)
        else next.delete(collectionId)
        return next
      })
      if (expand && !(collectionId in foldersRef.current)) {
        void loadFolders(collectionId)
      }
    },
    [loadFolders]
  )

  const toggleCollection = useCallback(
    (collectionId: string) => {
      const expand = !expandedCollectionsRef.current.has(collectionId)
      expandCollection(collectionId, expand)
    },
    [expandCollection]
  )

  const toggleFolder = useCallback((folderId: string) => {
    setExpandedFolders(prev => {
      const next = new Set(prev)
      if (next.has(folderId)) next.delete(folderId)
      else next.add(folderId)
      return next
    })
  }, [])

  const expandFolder = useCallback((folderId: string) => {
    setExpandedFolders(prev => {
      if (prev.has(folderId)) return prev
      const next = new Set(prev)
      next.add(folderId)
      return next
    })
  }, [])

  const forgetCollection = useCallback((id: string) => {
    setFoldersByCollection(prev => {
      if (!(id in prev)) return prev
      const next = { ...prev }
      delete next[id]
      return next
    })
    setExpandedCollections(prev => {
      if (!prev.has(id)) return prev
      const next = new Set(prev)
      next.delete(id)
      return next
    })
  }, [])

  const clearError = useCallback(() => setError(null), [])

  return {
    collections,
    foldersByCollection,
    expandedCollections,
    expandedFolders,
    loading,
    error,
    refreshCollections,
    loadFolders,
    refreshAll,
    expandCollection,
    toggleCollection,
    expandFolder,
    toggleFolder,
    forgetCollection,
    clearError
  }
}
