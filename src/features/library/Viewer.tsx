import { useCallback, useEffect, useRef, useState, type ReactNode } from 'react'
import { createPortal } from 'react-dom'
import {
  CheckIcon,
  ChevronLeftIcon,
  ChevronRightIcon,
  CopyIcon,
  HeartIcon,
  ImageIcon
} from '../../components/Icons'
import { copyText } from '../../lib/clipboard'
import { formatFileSize } from '../../lib/format'
import { imageUrl } from '../../lib/imageUrl'
import * as api from './api'
import { ConfirmDialog } from './ConfirmDialog'
import { EditMetadataDialog } from './EditMetadataDialog'
import type { GalleryImage, ImageDetails } from './types'

interface ViewerProps {
  image: GalleryImage
  canNavigate: boolean
  onClose: () => void
  onPrev: () => void
  onNext: () => void
  onFavoriteChanged: (updated: GalleryImage) => void
  onDetailsChanged: (details: ImageDetails) => void
  onDeleted: (imageId: string) => void
}

function errorMessage(caught: unknown): string {
  return caught instanceof Error ? caught.message : String(caught)
}

function extensionForFormat(format: string): string {
  switch (format.toUpperCase()) {
    case 'JPEG':
      return 'jpg'
    case 'PNG':
      return 'png'
    case 'WEBP':
      return 'webp'
    case 'GIF':
      return 'gif'
    default:
      return format.toLowerCase() || 'png'
  }
}

interface FactRowProps {
  label: string
  value: string | null | undefined
  copyValue?: string | null
  title?: string
  swatch?: string | null
}

function FactRow({ label, value, copyValue, title, swatch }: FactRowProps) {
  const [copied, setCopied] = useState(false)
  const timerRef = useRef<number | null>(null)

  useEffect(
    () => () => {
      if (timerRef.current !== null) window.clearTimeout(timerRef.current)
    },
    []
  )

  const handleCopy = async () => {
    if (!copyValue) return
    const ok = await copyText(copyValue)
    if (!ok) return
    setCopied(true)
    if (timerRef.current !== null) window.clearTimeout(timerRef.current)
    timerRef.current = window.setTimeout(() => setCopied(false), 1400)
  }

  const text = value?.trim() ? value.trim() : null
  const canCopy = Boolean(copyValue)
  let content: ReactNode
  if (!text) {
    content = <span className="fact-empty">—</span>
  } else if (canCopy) {
    content = (
      <button
        type="button"
        className="fact-value"
        data-copied={copied || undefined}
        title={title ?? `Copy ${label.toLowerCase()}`}
        onClick={() => void handleCopy()}
      >
        {swatch ? <span className="fact-swatch" style={{ backgroundColor: swatch }} aria-hidden /> : null}
        <span>{text}</span>
        {copied ? <CheckIcon width={11} height={11} /> : <CopyIcon width={11} height={11} />}
      </button>
    )
  } else {
    content = (
      <span className="fact-plain" title={title ?? text}>
        {swatch ? <span className="fact-swatch" style={{ backgroundColor: swatch }} aria-hidden /> : null}
        <span>{text}</span>
      </span>
    )
  }

  return (
    <div className="fact-row">
      <dt>{label}</dt>
      <dd>{content}</dd>
    </div>
  )
}

export function Viewer({
  image,
  canNavigate,
  onClose,
  onPrev,
  onNext,
  onFavoriteChanged,
  onDetailsChanged,
  onDeleted
}: ViewerProps) {
  const [details, setDetails] = useState<ImageDetails | null>(null)
  const [loading, setLoading] = useState(true)
  const [loadError, setLoadError] = useState<string | null>(null)
  const [reloadToken, setReloadToken] = useState(0)
  const [isFull, setIsFull] = useState(false)
  const [imageFailed, setImageFailed] = useState(false)
  const [copiedHex, setCopiedHex] = useState<string | null>(null)
  const [feedback, setFeedback] = useState<{ text: string; error: boolean } | null>(null)
  const [editOpen, setEditOpen] = useState(false)
  const [deleteOpen, setDeleteOpen] = useState(false)

  const rootRef = useRef<HTMLDivElement>(null)
  const feedbackTimer = useRef<number | null>(null)
  const copiedTimer = useRef<number | null>(null)

  const showFeedback = useCallback((text: string, error = false) => {
    setFeedback({ text, error })
    if (feedbackTimer.current !== null) window.clearTimeout(feedbackTimer.current)
    feedbackTimer.current = window.setTimeout(() => setFeedback(null), 2600)
  }, [])

  useEffect(() => {
    rootRef.current?.focus()
  }, [])

  useEffect(() => {
    let cancelled = false
    setLoading(true)
    setLoadError(null)
    setDetails(null)
    api
      .getImageDetails(image.id)
      .then(next => {
        if (!cancelled) setDetails(next)
      })
      .catch(caught => {
        if (!cancelled) setLoadError(errorMessage(caught))
      })
      .finally(() => {
        if (!cancelled) setLoading(false)
      })
    return () => {
      cancelled = true
    }
  }, [image.id, reloadToken])

  useEffect(() => {
    setIsFull(false)
    setImageFailed(false)
    setFeedback(null)
    setCopiedHex(null)
    setEditOpen(false)
    setDeleteOpen(false)
  }, [image.id])

  useEffect(
    () => () => {
      if (feedbackTimer.current !== null) window.clearTimeout(feedbackTimer.current)
      if (copiedTimer.current !== null) window.clearTimeout(copiedTimer.current)
    },
    []
  )

  const modalOpen = editOpen || deleteOpen

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (modalOpen) return
      const target = event.target as HTMLElement | null
      const typing =
        target instanceof HTMLInputElement ||
        target instanceof HTMLTextAreaElement ||
        target instanceof HTMLSelectElement ||
        target?.isContentEditable === true
      if (typing) return
      if (event.key === 'Escape') {
        event.preventDefault()
        onClose()
        return
      }
      if (event.key === 'ArrowLeft') {
        if (!canNavigate) return
        event.preventDefault()
        onPrev()
        return
      }
      if (event.key === 'ArrowRight') {
        if (!canNavigate) return
        event.preventDefault()
        onNext()
        return
      }
      if (event.key === 'Enter') {
        if (target?.closest('button, a, input, textarea, select, [role="button"]')) return
        event.preventDefault()
        setIsFull(value => !value)
      }
    }
    window.addEventListener('keydown', onKeyDown)
    return () => window.removeEventListener('keydown', onKeyDown)
  }, [modalOpen, onClose, onPrev, onNext, canNavigate])

  const handleToggleFavorite = async () => {
    if (!details) return
    try {
      const updated = await api.setImageFavorite(details.id, !details.isFavorite)
      setDetails(previous => (previous ? { ...previous, isFavorite: updated.isFavorite } : previous))
      onFavoriteChanged(updated)
      showFeedback(updated.isFavorite ? 'Added to favorites' : 'Removed from favorites')
    } catch (caught) {
      showFeedback(errorMessage(caught), true)
    }
  }

  const handleCopyHex = async (hex: string) => {
    const ok = await copyText(hex)
    if (!ok) {
      showFeedback('Could not copy to clipboard', true)
      return
    }
    setCopiedHex(hex)
    if (copiedTimer.current !== null) window.clearTimeout(copiedTimer.current)
    copiedTimer.current = window.setTimeout(() => setCopiedHex(null), 1500)
  }

  const handleExport = async () => {
    if (!details) return
    try {
      const { save } = await import('@tauri-apps/plugin-dialog')
      const destination = await save({
        title: 'Export image',
        defaultPath: details.filename,
        filters: [{ name: details.format, extensions: [extensionForFormat(details.format)] }]
      })
      if (!destination) return
      const savedPath = await api.exportImage(details.id, destination)
      const name = savedPath.split('/').pop() || savedPath
      showFeedback(`Exported ${name}`)
    } catch (caught) {
      showFeedback(errorMessage(caught), true)
    }
  }

  const handleSaved = (updated: ImageDetails) => {
    setDetails(updated)
    onDetailsChanged(updated)
    showFeedback('Metadata saved')
  }

  const title = details?.title?.trim() || image.title?.trim() || details?.filename || image.filename
  const filename = details?.filename ?? image.filename
  const favorite = details?.isFavorite ?? image.isFavorite
  const description = details?.description?.trim() || ''

  const viewer = (
    <div
      className="viewer"
      role="dialog"
      aria-modal="true"
      aria-label={`Image viewer: ${title}`}
      ref={rootRef}
      tabIndex={-1}
    >
      <div className="viewer-main">
        <header className="viewer-topbar">
          <span className="viewer-filename" title={filename}>
            {filename}
          </span>
          <div className="viewer-topbar-right">
            {isFull ? <span className="viewer-mode">Full resolution</span> : null}
            <button type="button" className="viewer-close" title="Close viewer (Esc)" onClick={onClose}>
              Close <kbd>Esc</kbd>
            </button>
          </div>
        </header>
        <div className="viewer-stage" data-full={isFull || undefined}>
          {imageFailed ? (
            <div className="viewer-fallback">
              <ImageIcon width={28} height={28} />
              <span>Could not load image</span>
            </div>
          ) : (
            <img
              key={`${image.id}-${isFull ? 'original' : 'preview'}`}
              className="viewer-image"
              src={imageUrl(image.id, isFull ? 'original' : 'preview')}
              alt={title}
              width={details?.width ?? image.width}
              height={details?.height ?? image.height}
              onError={() => setImageFailed(true)}
            />
          )}
          {canNavigate ? (
            <>
              <button
                type="button"
                className="viewer-nav viewer-nav-prev"
                aria-label="Previous image"
                title="Previous image (Left arrow)"
                onClick={onPrev}
              >
                <ChevronLeftIcon width={18} height={18} />
              </button>
              <button
                type="button"
                className="viewer-nav viewer-nav-next"
                aria-label="Next image"
                title="Next image (Right arrow)"
                onClick={onNext}
              >
                <ChevronRightIcon width={18} height={18} />
              </button>
            </>
          ) : null}
        </div>
      </div>

      <aside className="viewer-inspector" aria-label="Image metadata">
        <div className="inspector-scroll">
          {loading ? (
            <div className="inspector-loading" role="status">
              Loading metadata…
            </div>
          ) : loadError || !details ? (
            <div className="inspector-error" role="alert">
              <span>{loadError ?? 'Metadata unavailable'}</span>
              <button
                type="button"
                className="ghost-btn"
                onClick={() => setReloadToken(token => token + 1)}
              >
                Try again
              </button>
            </div>
          ) : (
            <>
              <div className="inspector-head">
                <div className="inspector-head-text">
                  <h2 className="inspector-title">{title}</h2>
                  <p className="inspector-description" data-empty={description ? undefined : true}>
                    {description || 'No description'}
                  </p>
                </div>
                <button
                  type="button"
                  className="inspector-favorite"
                  data-on={favorite || undefined}
                  title={favorite ? 'Remove from favorites' : 'Add to favorites'}
                  aria-label={favorite ? 'Remove from favorites' : 'Add to favorites'}
                  aria-pressed={favorite}
                  onClick={() => void handleToggleFavorite()}
                >
                  <HeartIcon width={14} height={14} filled={favorite} />
                </button>
              </div>

              <section className="inspector-section">
                <span className="eyebrow">File</span>
                <dl className="inspector-facts">
                  <FactRow label="Filename" value={details.filename} copyValue={details.filename} />
                  <FactRow
                    label="Path"
                    value={details.storageKey}
                    copyValue={details.storageKey}
                    title={details.storageKey}
                  />
                  <FactRow
                    label="Res"
                    value={`${details.width} × ${details.height}`}
                    copyValue={`${details.width}x${details.height}`}
                  />
                  <FactRow
                    label="Size"
                    value={formatFileSize(details.fileSize)}
                    copyValue={String(details.fileSize)}
                    title={`${details.fileSize} bytes`}
                  />
                  <FactRow label="Format" value={details.format} copyValue={details.format} />
                </dl>
              </section>

              <section className="inspector-section">
                <span className="eyebrow">Visual metadata</span>
                <dl className="inspector-facts">
                  <FactRow label="Tone" value={details.tone} copyValue={details.tone} />
                  <FactRow
                    label="Color"
                    value={details.dominantColor ? details.dominantColor.toUpperCase() : null}
                    copyValue={details.dominantColor}
                    swatch={details.dominantColor}
                  />
                  <FactRow label="Theme" value={details.visualTheme} copyValue={details.visualTheme} />
                  <FactRow label="Scheme" value={details.designScheme} copyValue={details.designScheme} />
                </dl>
              </section>

              <section className="inspector-section">
                <span className="eyebrow">Organization</span>
                <dl className="inspector-facts">
                  <FactRow
                    label="Collection"
                    value={details.collectionName}
                    copyValue={details.collectionName}
                  />
                  {details.folderName ? (
                    <FactRow label="Folder" value={details.folderName} copyValue={details.folderName} />
                  ) : null}
                  <FactRow label="Favorite" value={details.isFavorite ? 'Yes' : 'No'} />
                </dl>
                <div className="inspector-tags-wrap">
                  <span className="eyebrow">Tags</span>
                  <div className="inspector-tags">
                    {details.tags.length === 0 ? (
                      <span className="inspector-empty">No tags</span>
                    ) : (
                      details.tags.map(tag => (
                        <span className="inspector-tag" key={tag.id}>
                          {tag.name}
                        </span>
                      ))
                    )}
                  </div>
                </div>
              </section>

              <section className="inspector-section">
                <div className="inspector-section-head">
                  <span className="eyebrow">Palette — click to copy</span>
                  {copiedHex ? (
                    <span className="palette-copied" role="status">
                      Copied {copiedHex.toUpperCase()}
                    </span>
                  ) : null}
                </div>
                {details.palette.length === 0 ? (
                  <p className="inspector-empty">No colors extracted.</p>
                ) : (
                  <div className="palette-grid">
                    {details.palette.map((hex, index) => (
                      <button
                        key={`${hex}-${index}`}
                        type="button"
                        className="palette-swatch"
                        style={{ backgroundColor: hex }}
                        title={`${hex.toUpperCase()} — click to copy`}
                        aria-label={`Copy ${hex}`}
                        onClick={() => void handleCopyHex(hex)}
                      >
                        <span className="palette-swatch-hex">{hex.toUpperCase()}</span>
                      </button>
                    ))}
                  </div>
                )}
              </section>
            </>
          )}
        </div>

        {feedback ? (
          <div className="viewer-feedback" data-error={feedback.error || undefined} role="status">
            {feedback.text}
          </div>
        ) : null}

        <footer className="inspector-actions">
          <button type="button" className="ghost-btn" disabled={!details} onClick={() => void handleExport()}>
            Export
          </button>
          <button
            type="button"
            className="action-btn"
            disabled={!details}
            onClick={() => setIsFull(value => !value)}
          >
            {isFull ? 'View Fit' : 'Open Full'}
          </button>
          <button type="button" className="ghost-btn" disabled={!details} onClick={() => setEditOpen(true)}>
            Edit
          </button>
          <button
            type="button"
            className="ghost-btn inspector-delete"
            disabled={!details}
            onClick={() => setDeleteOpen(true)}
          >
            Delete
          </button>
        </footer>
      </aside>

      {editOpen && details ? (
        <EditMetadataDialog details={details} onClose={() => setEditOpen(false)} onSaved={handleSaved} />
      ) : null}

      {deleteOpen && details ? (
        <ConfirmDialog
          title="Delete image"
          confirmLabel="Delete image"
          danger
          onClose={() => setDeleteOpen(false)}
          onConfirm={async () => {
            await api.deleteImage(details.id)
            onDeleted(details.id)
          }}
        >
          <p>
            Delete <strong>{title}</strong> from your library?
          </p>
          <p>
            This removes the managed original, thumbnail, preview and metadata. Files outside OmaMuse are never
            touched. This cannot be undone.
          </p>
        </ConfirmDialog>
      ) : null}
    </div>
  )

  return createPortal(viewer, document.body)
}
