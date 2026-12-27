import { useCallback, useEffect, useState, type FormEvent } from 'react'
import { Dialog } from '../../components/Dialog'
import { imageUrl } from '../../lib/imageUrl'
import { isNativeBridge } from '../../lib/ipc'
import type { ImportReport } from '../import/types'
import * as api from './api'
import { moveItem } from './carousel'
import type { ImageSetDetails } from './types'

const IMAGE_EXTENSIONS = ['jpg', 'jpeg', 'png', 'webp', 'gif']

interface ManageSetDialogProps {
  setId: string
  onClose: () => void
  onChanged: (details: ImageSetDetails) => void
  onGone: () => void
  onDeleted: () => void
}

function errorMessage(caught: unknown): string {
  return caught instanceof Error ? caught.message : String(caught)
}

export function ManageSetDialog({
  setId,
  onClose,
  onChanged,
  onGone,
  onDeleted
}: ManageSetDialogProps) {
  const [details, setDetails] = useState<ImageSetDetails | null>(null)
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [title, setTitle] = useState('')
  const [busy, setBusy] = useState(false)
  const [addBusy, setAddBusy] = useState(false)
  const [addReport, setAddReport] = useState<ImportReport | null>(null)
  const [confirmRemoveId, setConfirmRemoveId] = useState<string | null>(null)
  const [confirmDelete, setConfirmDelete] = useState(false)

  const load = useCallback(async () => {
    setLoading(true)
    setError(null)
    try {
      const next = await api.getImageSetDetails(setId)
      setDetails(next)
      setTitle(next.title ?? '')
    } catch (caught) {
      setError(errorMessage(caught))
    } finally {
      setLoading(false)
    }
  }, [setId])

  useEffect(() => {
    void load()
  }, [load])

  const applyDetails = (next: ImageSetDetails) => {
    setDetails(next)
    onChanged(next)
  }

  const handleRename = async (event: FormEvent) => {
    event.preventDefault()
    const trimmed = title.trim()
    if (!trimmed) {
      setError('Set title must not be empty.')
      return
    }
    setBusy(true)
    setError(null)
    try {
      const updated = await api.renameImageSet(setId, trimmed)
      setTitle(updated.title ?? '')
      applyDetails(updated)
    } catch (caught) {
      setError(errorMessage(caught))
    } finally {
      setBusy(false)
    }
  }

  const handleCover = async (imageId: string) => {
    setBusy(true)
    setError(null)
    try {
      applyDetails(await api.setImageSetCover(setId, imageId))
    } catch (caught) {
      setError(errorMessage(caught))
    } finally {
      setBusy(false)
    }
  }

  const handleMove = async (index: number, delta: -1 | 1) => {
    if (!details) return
    const ids = details.images.map(image => image.id)
    const reordered = moveItem(ids, index, delta)
    if (!reordered) return
    setBusy(true)
    setError(null)
    try {
      applyDetails(await api.reorderImageSet(setId, reordered))
    } catch (caught) {
      setError(errorMessage(caught))
    } finally {
      setBusy(false)
    }
  }

  const handleRemove = async (imageId: string) => {
    setBusy(true)
    setError(null)
    try {
      const next = await api.removeImageFromSet(setId, imageId)
      setConfirmRemoveId(null)
      if (!next) {
        onGone()
        return
      }
      applyDetails(next)
    } catch (caught) {
      setError(errorMessage(caught))
    } finally {
      setBusy(false)
    }
  }

  const handleAddImages = async () => {
    if (!isNativeBridge()) {
      setError('Adding images needs the OmaMuse desktop window. Run npm run desktop.')
      return
    }
    if (addBusy || busy) return
    setError(null)
    try {
      const { open } = await import('@tauri-apps/plugin-dialog')
      const selected = await open({
        title: 'Add images to set',
        multiple: true,
        filters: [{ name: 'Images', extensions: IMAGE_EXTENSIONS }]
      })
      if (!selected) return
      const paths = Array.isArray(selected) ? selected : [selected]
      if (paths.length === 0) return
      setAddBusy(true)
      const report = await api.addImagesToSet(setId, paths)
      setAddReport(report)
      if (report.imported > 0) {
        const next = await api.getImageSetDetails(setId)
        setTitle(current => current || (next.title ?? ''))
        applyDetails(next)
      }
    } catch (caught) {
      setError(errorMessage(caught))
    } finally {
      setAddBusy(false)
    }
  }

  const handleDeleteSet = async () => {
    setBusy(true)
    setError(null)
    try {
      await api.deleteImageSet(setId)
      onDeleted()
    } catch (caught) {
      setError(errorMessage(caught))
      setBusy(false)
    }
  }

  const working = busy || addBusy
  const failedMessages =
    addReport?.items
      .filter(item => item.status === 'failed' && item.message)
      .slice(0, 3)
      .map(item => `${item.filename || item.sourcePath}: ${item.message}`) ?? []

  return (
    <Dialog
      title="Manage image set"
      wide
      onClose={onClose}
      footer={
        <button type="button" className="action-btn" onClick={onClose}>
          Done
        </button>
      }
    >
      {loading ? (
        <div className="inspector-loading" role="status">
          Loading set…
        </div>
      ) : error && !details ? (
        <div className="inspector-error" role="alert">
          <span>{error}</span>
          <button type="button" className="ghost-btn" onClick={() => void load()}>
            Try again
          </button>
        </div>
      ) : details ? (
        <div className="set-manager">
          <form className="set-rename-form" onSubmit={handleRename}>
            <label className="field">
              <span className="field-label">Set title</span>
              <input
                className="text-input"
                data-autofocus
                value={title}
                onChange={event => setTitle(event.target.value)}
                disabled={working}
                maxLength={200}
                autoComplete="off"
                placeholder="Untitled set"
              />
            </label>
            <button
              type="submit"
              className="action-btn"
              disabled={working || !title.trim() || title.trim() === (details.title ?? '')}
            >
              Rename
            </button>
          </form>

          <div className="set-members-head">
            <span className="eyebrow">Images — {details.images.length}</span>
            <span className="set-members-hint">Order controls the viewer carousel.</span>
          </div>
          <ol className="set-members">
            {details.images.map((image, index) => {
              const isCover = image.id === details.coverImageId
              return (
                <li className="set-member" key={image.id} data-cover={isCover || undefined}>
                  <div className="set-member-thumb">
                    <img src={imageUrl(image.id, 'thumb')} alt="" loading="lazy" />
                  </div>
                  <div className="set-member-info">
                    <span className="set-member-name" title={image.filename}>
                      {image.filename}
                    </span>
                    <span className="set-member-meta">
                      {image.width}×{image.height} · {image.format}
                    </span>
                  </div>
                  <div className="set-member-actions">
                    {isCover ? (
                      <span className="set-cover-badge">Cover</span>
                    ) : (
                      <button
                        type="button"
                        className="set-member-btn"
                        disabled={working}
                        title="Use as set cover"
                        onClick={() => void handleCover(image.id)}
                      >
                        Cover
                      </button>
                    )}
                    <button
                      type="button"
                      className="set-member-btn"
                      disabled={working || index === 0}
                      title="Move earlier"
                      aria-label={`Move ${image.filename} earlier`}
                      onClick={() => void handleMove(index, -1)}
                    >
                      Up
                    </button>
                    <button
                      type="button"
                      className="set-member-btn"
                      disabled={working || index === details.images.length - 1}
                      title="Move later"
                      aria-label={`Move ${image.filename} later`}
                      onClick={() => void handleMove(index, 1)}
                    >
                      Down
                    </button>
                    <button
                      type="button"
                      className="set-member-btn set-member-remove"
                      disabled={working}
                      title="Remove from set (keeps the image in your library)"
                      onClick={() => setConfirmRemoveId(image.id)}
                    >
                      Remove
                    </button>
                  </div>
                  {confirmRemoveId === image.id ? (
                    <div className="set-confirm">
                      <span>
                        Remove <strong>{image.filename}</strong> from this set? The image stays in
                        your library as a single image. Other images and files are not deleted.
                      </span>
                      <div className="set-confirm-actions">
                        <button
                          type="button"
                          className="ghost-btn"
                          disabled={busy}
                          onClick={() => setConfirmRemoveId(null)}
                        >
                          Cancel
                        </button>
                        <button
                          type="button"
                          className="action-btn action-btn-danger"
                          disabled={busy}
                          onClick={() => void handleRemove(image.id)}
                        >
                          {busy ? 'Removing…' : 'Remove from set'}
                        </button>
                      </div>
                    </div>
                  ) : null}
                </li>
              )
            })}
          </ol>

          <div className="set-add-row">
            <button
              type="button"
              className="ghost-btn"
              disabled={working}
              onClick={() => void handleAddImages()}
            >
              {addBusy ? 'Adding images…' : 'Add images…'}
            </button>
            {addReport ? (
              <span className="set-add-report" role="status">
                {addReport.imported} added
                {addReport.duplicatesSkipped > 0
                  ? ` · ${addReport.duplicatesSkipped} duplicates skipped`
                  : ''}
                {addReport.failed > 0 ? ` · ${addReport.failed} failed` : ''}
              </span>
            ) : null}
          </div>
          {failedMessages.length > 0 ? (
            <ul className="set-add-errors">
              {failedMessages.map((message, index) => (
                <li key={index}>{message}</li>
              ))}
            </ul>
          ) : null}

          <div className="set-danger-zone">
            {!confirmDelete ? (
              <button
                type="button"
                className="ghost-btn set-delete-btn"
                disabled={working}
                onClick={() => setConfirmDelete(true)}
              >
                Delete set…
              </button>
            ) : (
              <div className="set-confirm">
                <span>
                  Delete this set and all <strong>{details.images.length}</strong> images in it? This
                  removes their managed originals, thumbnails, previews and metadata. Files outside
                  OmaMuse are never touched. This cannot be undone.
                </span>
                <div className="set-confirm-actions">
                  <button
                    type="button"
                    className="ghost-btn"
                    disabled={busy}
                    onClick={() => setConfirmDelete(false)}
                  >
                    Cancel
                  </button>
                  <button
                    type="button"
                    className="action-btn action-btn-danger"
                    disabled={busy}
                    onClick={() => void handleDeleteSet()}
                  >
                    {busy ? 'Deleting…' : 'Delete set'}
                  </button>
                </div>
              </div>
            )}
          </div>

          {error ? (
            <p className="dialog-error" role="alert">
              {error}
            </p>
          ) : null}
        </div>
      ) : null}
    </Dialog>
  )
}
