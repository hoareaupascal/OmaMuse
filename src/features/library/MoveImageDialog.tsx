import { useEffect, useMemo, useState } from 'react'
import { Dialog } from '../../components/Dialog'
import * as api from './api'
import type { CollectionSummary, FolderSummary, GalleryImage } from './types'

interface MoveImageDialogProps {
  image: GalleryImage
  onClose: () => void
  onMoved: (updated: GalleryImage) => void
}

interface FlatFolder {
  folder: FolderSummary
  depth: number
}

function flattenFolders(folders: FolderSummary[]): FlatFolder[] {
  const byParent = new Map<string | null, FolderSummary[]>()
  for (const folder of folders) {
    const key = folder.parentId
    const list = byParent.get(key) ?? []
    list.push(folder)
    byParent.set(key, list)
  }
  for (const list of byParent.values()) {
    list.sort((a, b) => a.sortOrder - b.sortOrder || a.name.localeCompare(b.name))
  }
  const output: FlatFolder[] = []
  const visit = (parentId: string | null, depth: number) => {
    for (const folder of byParent.get(parentId) ?? []) {
      output.push({ folder, depth })
      visit(folder.id, depth + 1)
    }
  }
  visit(null, 0)
  return output
}

export function MoveImageDialog({ image, onClose, onMoved }: MoveImageDialogProps) {
  const [collections, setCollections] = useState<CollectionSummary[]>([])
  const [collectionId, setCollectionId] = useState(image.collectionId)
  const [folders, setFolders] = useState<FolderSummary[]>([])
  const [folderId, setFolderId] = useState<string | null>(image.folderId)
  const [loadingCollections, setLoadingCollections] = useState(true)
  const [loadingFolders, setLoadingFolders] = useState(true)
  const [submitting, setSubmitting] = useState(false)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    let cancelled = false
    setLoadingCollections(true)
    api
      .listCollections()
      .then(next => {
        if (!cancelled) {
          setCollections(next)
          setError(null)
        }
      })
      .catch(caught => {
        if (!cancelled) setError(caught instanceof Error ? caught.message : String(caught))
      })
      .finally(() => {
        if (!cancelled) setLoadingCollections(false)
      })
    return () => {
      cancelled = true
    }
  }, [])

  useEffect(() => {
    let cancelled = false
    setLoadingFolders(true)
    api
      .listFolders(collectionId)
      .then(next => {
        if (!cancelled) setFolders(next)
      })
      .catch(caught => {
        if (!cancelled) {
          setFolders([])
          setError(caught instanceof Error ? caught.message : String(caught))
        }
      })
      .finally(() => {
        if (!cancelled) setLoadingFolders(false)
      })
    return () => {
      cancelled = true
    }
  }, [collectionId])

  useEffect(() => {
    if (!loadingFolders && folderId && !folders.some(folder => folder.id === folderId)) {
      setFolderId(null)
    }
  }, [folders, loadingFolders, folderId])

  const flatFolders = useMemo(() => flattenFolders(folders), [folders])
  const isSet = image.kind === 'set'
  const imageLabel = image.title?.trim() || (isSet ? 'Untitled set' : image.filename)
  const noun = isSet ? 'set' : 'image'

  const handleCollectionChange = (nextId: string) => {
    setCollectionId(nextId)
    setFolderId(nextId === image.collectionId ? image.folderId : null)
  }

  const handleSubmit = async () => {
    setSubmitting(true)
    setError(null)
    try {
      const updated = isSet
        ? await api.moveImageSet(image.id, collectionId, folderId)
        : await api.moveImage(image.id, collectionId, folderId)
      onMoved(updated)
      onClose()
    } catch (caught) {
      setError(caught instanceof Error ? caught.message : String(caught))
    } finally {
      setSubmitting(false)
    }
  }

  const busy = submitting || loadingCollections || loadingFolders

  return (
    <Dialog
      title={isSet ? 'Move set' : 'Move image'}
      onClose={onClose}
      footer={
        <>
          <button type="button" className="ghost-btn" onClick={onClose} disabled={submitting}>
            Cancel
          </button>
          <button
            type="button"
            className="action-btn"
            onClick={() => void handleSubmit()}
            disabled={busy || !collectionId}
          >
            {submitting ? 'Moving…' : `Move ${noun}`}
          </button>
        </>
      }
    >
      <p className="dialog-note">
        Move <strong>{imageLabel}</strong> to a collection or folder.
        {isSet ? ' All images in the set move together.' : ''}
      </p>
      <label className="field">
        <span className="field-label">Collection</span>
        <select
          className="select-input"
          data-autofocus
          value={collectionId}
          disabled={loadingCollections || submitting}
          onChange={event => handleCollectionChange(event.target.value)}
        >
          {collections.map(collection => (
            <option key={collection.id} value={collection.id}>
              {collection.name}
            </option>
          ))}
        </select>
      </label>
      <label className="field">
        <span className="field-label">Folder</span>
        <select
          className="select-input"
          value={folderId ?? ''}
          disabled={loadingFolders || submitting}
          onChange={event => setFolderId(event.target.value || null)}
        >
          <option value="">Collection root (no folder)</option>
          {flatFolders.map(({ folder, depth }) => (
            <option key={folder.id} value={folder.id}>
              {depth > 0 ? `${'— '.repeat(depth)}` : ''}
              {folder.name}
            </option>
          ))}
        </select>
      </label>
      {error ? (
        <p className="dialog-error" role="alert">
          {error}
        </p>
      ) : null}
    </Dialog>
  )
}
