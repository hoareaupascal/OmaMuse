import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type ReactNode,
  type TouchEvent as ReactTouchEvent,
  type WheelEvent as ReactWheelEvent
} from 'react'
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
import { wrapIndex } from './carousel'
import { ConfirmDialog } from './ConfirmDialog'
import { EditMetadataDialog } from './EditMetadataDialog'
import { EditSetMetadataDialog } from './EditSetMetadataDialog'
import { ManageSetDialog } from './ManageSetDialog'
import type { GalleryImage, ImageDetails, ImageSetDetails } from './types'

interface ViewerProps {
  card: GalleryImage
  canNavigate: boolean
  onClose: () => void
  onPrev: () => void
  onNext: () => void
  onFavoriteChanged: (updated: GalleryImage) => void
  onDetailsChanged: (details: ImageDetails) => void
  onSetChanged: (details: ImageSetDetails) => void
  onSetGone: () => void
  onDeleted: (cardId: string) => void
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

interface SingleViewerProps {
  image: GalleryImage
  canNavigate: boolean
  onClose: () => void
  onPrev: () => void
  onNext: () => void
  onFavoriteChanged: (updated: GalleryImage) => void
  onDetailsChanged: (details: ImageDetails) => void
  onDeleted: (imageId: string) => void
}

function SingleImageViewer({
  image,
  canNavigate,
  onClose,
  onPrev,
  onNext,
  onFavoriteChanged,
  onDetailsChanged,
  onDeleted
}: SingleViewerProps) {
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

interface SetViewerProps {
  card: GalleryImage
  onClose: () => void
  onFavoriteChanged: (updated: GalleryImage) => void
  onSetChanged: (details: ImageSetDetails) => void
  onSetGone: () => void
  onDeleted: (cardId: string) => void
}

function SetViewer({
  card,
  onClose,
  onFavoriteChanged,
  onSetChanged,
  onSetGone,
  onDeleted
}: SetViewerProps) {
  const [setDetails, setSetDetails] = useState<ImageSetDetails | null>(null)
  const [loading, setLoading] = useState(true)
  const [loadError, setLoadError] = useState<string | null>(null)
  const [reloadToken, setReloadToken] = useState(0)
  const [currentImageId, setCurrentImageId] = useState<string | null>(card.coverImageId)
  const [isFull, setIsFull] = useState(false)
  const [imageFailed, setImageFailed] = useState(false)
  const [copiedHex, setCopiedHex] = useState<string | null>(null)
  const [feedback, setFeedback] = useState<{ text: string; error: boolean } | null>(null)
  const [editOpen, setEditOpen] = useState(false)
  const [manageOpen, setManageOpen] = useState(false)
  const [deleteOpen, setDeleteOpen] = useState(false)
  const [removeOpen, setRemoveOpen] = useState(false)

  const rootRef = useRef<HTMLDivElement>(null)
  const feedbackTimer = useRef<number | null>(null)
  const copiedTimer = useRef<number | null>(null)
  const wheelAccum = useRef(0)
  const wheelLock = useRef(0)
  const touchStartX = useRef<number | null>(null)

  const showFeedback = useCallback((text: string, error = false) => {
    setFeedback({ text, error })
    if (feedbackTimer.current !== null) window.clearTimeout(feedbackTimer.current)
    feedbackTimer.current = window.setTimeout(() => setFeedback(null), 2600)
  }, [])

  useEffect(() => {
    rootRef.current?.focus()
  }, [])

  useEffect(() => {
    setCurrentImageId(card.coverImageId)
  }, [card.id])

  useEffect(() => {
    let cancelled = false
    setLoading(true)
    setLoadError(null)
    setSetDetails(null)
    api
      .getImageSetDetails(card.id)
      .then(next => {
        if (cancelled) return
        setSetDetails(next)
        setCurrentImageId(previous => {
          if (previous && next.images.some(image => image.id === previous)) return previous
          if (next.images.some(image => image.id === next.coverImageId)) return next.coverImageId
          return next.images[0]?.id ?? null
        })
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
  }, [card.id, reloadToken])

  useEffect(
    () => () => {
      if (feedbackTimer.current !== null) window.clearTimeout(feedbackTimer.current)
      if (copiedTimer.current !== null) window.clearTimeout(copiedTimer.current)
    },
    []
  )

  const images = setDetails?.images ?? []
  const foundIndex = images.findIndex(image => image.id === currentImageId)
  const currentIndex = foundIndex >= 0 ? foundIndex : 0
  const current = images[currentIndex] ?? null
  const currentId = current?.id ?? card.coverImageId

  useEffect(() => {
    setIsFull(false)
    setImageFailed(false)
    setCopiedHex(null)
  }, [currentId])

  const go = useCallback(
    (delta: -1 | 1) => {
      if (images.length < 2) return
      const nextIndex = wrapIndex(currentIndex, delta, images.length)
      setCurrentImageId(images[nextIndex].id)
    },
    [images, currentIndex]
  )

  const modalOpen = editOpen || manageOpen || deleteOpen || removeOpen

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
        if (images.length < 2) return
        event.preventDefault()
        go(-1)
        return
      }
      if (event.key === 'ArrowRight') {
        if (images.length < 2) return
        event.preventDefault()
        go(1)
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
  }, [modalOpen, onClose, go, images.length])

  const handleToggleFavorite = async () => {
    if (!setDetails) return
    try {
      const updated = await api.setImageSetFavorite(setDetails.id, !setDetails.isFavorite)
      setSetDetails(previous =>
        previous ? { ...previous, isFavorite: updated.isFavorite } : previous
      )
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
    if (!current) return
    try {
      const { save } = await import('@tauri-apps/plugin-dialog')
      const destination = await save({
        title: 'Export image',
        defaultPath: current.filename,
        filters: [{ name: current.format, extensions: [extensionForFormat(current.format)] }]
      })
      if (!destination) return
      const savedPath = await api.exportImage(current.id, destination)
      const name = savedPath.split('/').pop() || savedPath
      showFeedback(`Exported ${name}`)
    } catch (caught) {
      showFeedback(errorMessage(caught), true)
    }
  }

  const handleSetSaved = (updated: ImageSetDetails) => {
    setSetDetails(updated)
    onSetChanged(updated)
    showFeedback('Set metadata saved')
  }

  const handleManageChanged = (updated: ImageSetDetails) => {
    setSetDetails(updated)
    setCurrentImageId(previous =>
      previous && updated.images.some(image => image.id === previous)
        ? previous
        : updated.images.some(image => image.id === updated.coverImageId)
          ? updated.coverImageId
          : updated.images[0]?.id ?? null
    )
    onSetChanged(updated)
  }

  const handleManageGone = () => {
    setManageOpen(false)
    setRemoveOpen(false)
    onSetGone()
  }

  const handleRemoveConfirm = async () => {
    if (!setDetails || !current) return
    await api.removeImageFromSet(setDetails.id, current.id).then(next => {
      setRemoveOpen(false)
      if (!next) {
        onSetGone()
        return
      }
      setSetDetails(next)
      setCurrentImageId(previous =>
        previous && next.images.some(image => image.id === previous)
          ? previous
          : next.images.some(image => image.id === next.coverImageId)
            ? next.coverImageId
            : next.images[0]?.id ?? null
      )
      onSetChanged(next)
      showFeedback('Removed image from set')
    })
  }

  const handleDeleteConfirm = async () => {
    if (!setDetails) return
    await api.deleteImageSet(setDetails.id)
    onDeleted(setDetails.id)
  }

  const handleWheel = (event: ReactWheelEvent<HTMLDivElement>) => {
    if (isFull || images.length < 2) return
    const horizontal =
      Math.abs(event.deltaX) > Math.abs(event.deltaY)
        ? event.deltaX
        : event.shiftKey
          ? event.deltaY
          : 0
    if (!horizontal) return
    event.preventDefault()
    wheelAccum.current += horizontal
    const now = typeof performance !== 'undefined' ? performance.now() : Date.now()
    if (Math.abs(wheelAccum.current) > 40 && now - wheelLock.current > 280) {
      go(wheelAccum.current > 0 ? 1 : -1)
      wheelAccum.current = 0
      wheelLock.current = now
    }
  }

  const handleTouchStart = (event: ReactTouchEvent<HTMLDivElement>) => {
    if (isFull || images.length < 2) return
    touchStartX.current = event.touches[0]?.clientX ?? null
  }

  const handleTouchEnd = (event: ReactTouchEvent<HTMLDivElement>) => {
    if (isFull || images.length < 2 || touchStartX.current === null) return
    const endX = event.changedTouches[0]?.clientX ?? touchStartX.current
    const delta = endX - touchStartX.current
    touchStartX.current = null
    if (Math.abs(delta) > 45) go(delta < 0 ? 1 : -1)
  }

  const title = setDetails?.title?.trim() || card.title?.trim() || 'Untitled set'
  const filename = current?.filename ?? card.filename
  const favorite = setDetails?.isFavorite ?? card.isFavorite
  const description = setDetails?.description?.trim() || ''
  const totalImages = images.length || card.imageCount
  const displayImageId = current?.id ?? card.coverImageId
  const displayWidth = current?.width ?? card.width
  const displayHeight = current?.height ?? card.height

  const viewer = (
    <div
      className="viewer"
      role="dialog"
      aria-modal="true"
      aria-label={`Image set viewer: ${title}`}
      ref={rootRef}
      tabIndex={-1}
    >
      <div className="viewer-main">
        <header className="viewer-topbar">
          <div className="viewer-topbar-left">
            <span className="viewer-filename" title={filename}>
              {filename}
            </span>
            {setDetails ? (
              <span className="viewer-position" aria-live="polite">
                {currentIndex + 1} / {totalImages}
              </span>
            ) : null}
            {setDetails?.title ? (
              <span className="viewer-set-title" title={setDetails.title}>
                {setDetails.title}
              </span>
            ) : null}
          </div>
          <div className="viewer-topbar-right">
            {isFull ? <span className="viewer-mode">Full resolution</span> : null}
            <button type="button" className="viewer-close" title="Close viewer (Esc)" onClick={onClose}>
              Close <kbd>Esc</kbd>
            </button>
          </div>
        </header>
        <div
          className="viewer-stage"
          data-full={isFull || undefined}
          onWheel={handleWheel}
          onTouchStart={handleTouchStart}
          onTouchEnd={handleTouchEnd}
        >
          {imageFailed ? (
            <div className="viewer-fallback">
              <ImageIcon width={28} height={28} />
              <span>Could not load image</span>
            </div>
          ) : (
            <img
              key={`${displayImageId}-${isFull ? 'original' : 'preview'}`}
              className="viewer-image"
              src={imageUrl(displayImageId, isFull ? 'original' : 'preview')}
              alt={title}
              width={displayWidth}
              height={displayHeight}
              onError={() => setImageFailed(true)}
            />
          )}
          {images.length > 1 ? (
            <>
              <button
                type="button"
                className="viewer-nav viewer-nav-prev"
                aria-label="Previous image in set"
                title="Previous image in set (Left arrow)"
                onClick={() => go(-1)}
              >
                <ChevronLeftIcon width={18} height={18} />
              </button>
              <button
                type="button"
                className="viewer-nav viewer-nav-next"
                aria-label="Next image in set"
                title="Next image in set (Right arrow)"
                onClick={() => go(1)}
              >
                <ChevronRightIcon width={18} height={18} />
              </button>
            </>
          ) : null}
        </div>
        {images.length > 1 ? (
          <div className="viewer-strip" role="group" aria-label="Images in set">
            {images.map((image, index) => (
              <button
                key={image.id}
                type="button"
                className="viewer-thumb"
                data-active={index === currentIndex || undefined}
                aria-label={`Show ${image.filename} (${index + 1} of ${images.length})`}
                aria-pressed={index === currentIndex}
                title={image.filename}
                onClick={() => setCurrentImageId(image.id)}
              >
                <img src={imageUrl(image.id, 'thumb')} alt="" loading="lazy" />
              </button>
            ))}
          </div>
        ) : null}
      </div>

      <aside className="viewer-inspector" aria-label="Image set metadata">
        <div className="inspector-scroll">
          {loading ? (
            <div className="inspector-loading" role="status">
              Loading set metadata…
            </div>
          ) : loadError || !setDetails ? (
            <div className="inspector-error" role="alert">
              <span>{loadError ?? 'Set metadata unavailable'}</span>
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
                <span className="eyebrow">Set</span>
                <dl className="inspector-facts">
                  <FactRow label="Images" value={`${setDetails.images.length}`} />
                  <FactRow
                    label="Collection"
                    value={setDetails.collectionName}
                    copyValue={setDetails.collectionName}
                  />
                  {setDetails.folderName ? (
                    <FactRow
                      label="Folder"
                      value={setDetails.folderName}
                      copyValue={setDetails.folderName}
                    />
                  ) : null}
                  <FactRow
                    label="Theme"
                    value={setDetails.visualTheme}
                    copyValue={setDetails.visualTheme}
                  />
                  <FactRow
                    label="Scheme"
                    value={setDetails.designScheme}
                    copyValue={setDetails.designScheme}
                  />
                  <FactRow label="Favorite" value={setDetails.isFavorite ? 'Yes' : 'No'} />
                </dl>
                <div className="inspector-tags-wrap">
                  <span className="eyebrow">Tags</span>
                  <div className="inspector-tags">
                    {setDetails.tags.length === 0 ? (
                      <span className="inspector-empty">No tags</span>
                    ) : (
                      setDetails.tags.map(tag => (
                        <span className="inspector-tag" key={tag.id}>
                          {tag.name}
                        </span>
                      ))
                    )}
                  </div>
                </div>
              </section>

              {current ? (
                <section className="inspector-section">
                  <span className="eyebrow">
                    Current image — {currentIndex + 1} / {totalImages}
                  </span>
                  <dl className="inspector-facts">
                    <FactRow label="Filename" value={current.filename} copyValue={current.filename} />
                    <FactRow
                      label="Path"
                      value={current.storageKey}
                      copyValue={current.storageKey}
                      title={current.storageKey}
                    />
                    <FactRow
                      label="Res"
                      value={`${current.width} × ${current.height}`}
                      copyValue={`${current.width}x${current.height}`}
                    />
                    <FactRow
                      label="Size"
                      value={formatFileSize(current.fileSize)}
                      copyValue={String(current.fileSize)}
                      title={`${current.fileSize} bytes`}
                    />
                    <FactRow label="Format" value={current.format} copyValue={current.format} />
                    <FactRow label="Tone" value={current.tone} copyValue={current.tone} />
                    <FactRow
                      label="Color"
                      value={current.dominantColor ? current.dominantColor.toUpperCase() : null}
                      copyValue={current.dominantColor}
                      swatch={current.dominantColor}
                    />
                  </dl>
                  <button
                    type="button"
                    className="ghost-btn inspector-inline-action"
                    disabled={setDetails.images.length <= 1}
                    onClick={() => setRemoveOpen(true)}
                  >
                    Remove from set…
                  </button>
                </section>
              ) : null}

              <section className="inspector-section">
                <div className="inspector-section-head">
                  <span className="eyebrow">Palette — click to copy</span>
                  {copiedHex ? (
                    <span className="palette-copied" role="status">
                      Copied {copiedHex.toUpperCase()}
                    </span>
                  ) : null}
                </div>
                {!current || current.palette.length === 0 ? (
                  <p className="inspector-empty">No colors extracted.</p>
                ) : (
                  <div className="palette-grid">
                    {current.palette.map((hex, index) => (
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
          <button type="button" className="ghost-btn" disabled={!current} onClick={() => void handleExport()}>
            Export
          </button>
          <button
            type="button"
            className="action-btn"
            disabled={!current}
            onClick={() => setIsFull(value => !value)}
          >
            {isFull ? 'View Fit' : 'Open Full'}
          </button>
          <button
            type="button"
            className="ghost-btn"
            disabled={!setDetails}
            onClick={() => setEditOpen(true)}
          >
            Edit
          </button>
          <button
            type="button"
            className="ghost-btn"
            disabled={!setDetails}
            onClick={() => setManageOpen(true)}
          >
            Manage set
          </button>
          <button
            type="button"
            className="ghost-btn inspector-delete inspector-delete-wide"
            disabled={!setDetails}
            onClick={() => setDeleteOpen(true)}
          >
            Delete set
          </button>
        </footer>
      </aside>

      {editOpen && setDetails ? (
        <EditSetMetadataDialog
          set={setDetails}
          onClose={() => setEditOpen(false)}
          onSaved={handleSetSaved}
        />
      ) : null}

      {manageOpen && setDetails ? (
        <ManageSetDialog
          setId={setDetails.id}
          onClose={() => setManageOpen(false)}
          onChanged={handleManageChanged}
          onGone={handleManageGone}
          onDeleted={() => {
            setManageOpen(false)
            onDeleted(setDetails.id)
          }}
        />
      ) : null}

      {removeOpen && setDetails && current ? (
        <ConfirmDialog
          title="Remove image from set"
          confirmLabel="Remove from set"
          onClose={() => setRemoveOpen(false)}
          onConfirm={handleRemoveConfirm}
        >
          <p>
            Remove <strong>{current.filename}</strong> from <strong>{title}</strong>?
          </p>
          <p>
            The image stays in your library as a single-image entry. Other images, files and the set are
            not deleted.
          </p>
        </ConfirmDialog>
      ) : null}

      {deleteOpen && setDetails ? (
        <ConfirmDialog
          title="Delete set"
          confirmLabel="Delete set"
          danger
          onClose={() => setDeleteOpen(false)}
          onConfirm={handleDeleteConfirm}
        >
          <p>
            Delete the set <strong>{title}</strong> and all {setDetails.images.length} images in it?
          </p>
          <p>
            This removes the managed originals, thumbnails, previews and metadata. Files outside OmaMuse
            are never touched. This cannot be undone.
          </p>
        </ConfirmDialog>
      ) : null}
    </div>
  )

  return createPortal(viewer, document.body)
}

/** Integrated viewer for standalone images and multi-image sets. */
export function Viewer({
  card,
  canNavigate,
  onClose,
  onPrev,
  onNext,
  onFavoriteChanged,
  onDetailsChanged,
  onSetChanged,
  onSetGone,
  onDeleted
}: ViewerProps) {
  if (card.kind === 'set') {
    return (
      <SetViewer
        card={card}
        onClose={onClose}
        onFavoriteChanged={onFavoriteChanged}
        onSetChanged={onSetChanged}
        onSetGone={onSetGone}
        onDeleted={onDeleted}
      />
    )
  }
  return (
    <SingleImageViewer
      image={card}
      canNavigate={canNavigate}
      onClose={onClose}
      onPrev={onPrev}
      onNext={onNext}
      onFavoriteChanged={onFavoriteChanged}
      onDetailsChanged={onDetailsChanged}
      onDeleted={onDeleted}
    />
  )
}
