import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from 'react'
import { ContextMenu } from '../../components/ContextMenu'
import { CloseIcon, ImageIcon } from '../../components/Icons'
import * as api from './api'
import { ConfirmDialog } from './ConfirmDialog'
import { ImageCard } from './ImageCard'
import { ManageSetDialog } from './ManageSetDialog'
import { MoveImageDialog } from './MoveImageDialog'
import { TextPromptDialog } from './TextPromptDialog'
import { Viewer } from './Viewer'
import type {
  GalleryFilters,
  GalleryImage,
  GalleryScope,
  GallerySort,
  ImageDetails,
  ImageSetDetails
} from './types'

const GALLERY_GAP = 12
const MIN_COLUMN_WIDTH = 270
const HORIZONTAL_PADDING = 28
const ESTIMATED_CAPTION_HEIGHT = 46

interface GalleryProps {
  scope: GalleryScope
  collectionId: string | null
  folderId: string | null
  filters: GalleryFilters
  sort: GallerySort
  refreshKey: number
  selectedImageId: string | null
  onSelectImage: (id: string | null) => void
  onMutated: () => void
  onViewerOpenChange?: (open: boolean) => void
  emptyState: ReactNode
}

function errorMessage(caught: unknown): string {
  return caught instanceof Error ? caught.message : String(caught)
}

export function Gallery({
  scope,
  collectionId,
  folderId,
  filters,
  sort,
  refreshKey,
  selectedImageId,
  onSelectImage,
  onMutated,
  onViewerOpenChange,
  emptyState
}: GalleryProps) {
  const [items, setItems] = useState<GalleryImage[]>([])
  const [total, setTotal] = useState(0)
  const [loading, setLoading] = useState(true)
  const [loadingMore, setLoadingMore] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [actionError, setActionError] = useState<string | null>(null)
  const [width, setWidth] = useState(0)
  const [menu, setMenu] = useState<{ image: GalleryImage; x: number; y: number } | null>(null)
  const [moveTarget, setMoveTarget] = useState<GalleryImage | null>(null)
  const [viewerImage, setViewerImage] = useState<GalleryImage | null>(null)
  const [manageTarget, setManageTarget] = useState<GalleryImage | null>(null)
  const [renameTarget, setRenameTarget] = useState<GalleryImage | null>(null)
  const [deleteSetTarget, setDeleteSetTarget] = useState<GalleryImage | null>(null)

  const hasActiveFilters = Boolean(
    filters.search ||
      filters.format ||
      filters.tone ||
      filters.dominantColor ||
      filters.visualTheme ||
      filters.designScheme ||
      filters.minLongEdge ||
      filters.tagId
  )

  const galleryRef = useRef<HTMLDivElement>(null)
  const sentinelRef = useRef<HTMLDivElement>(null)
  const requestIdRef = useRef(0)
  const loadingMoreRef = useRef(false)

  const loadPage = useCallback(
    async (offset: number, append: boolean) => {
      if (append && loadingMoreRef.current) return
      const requestId = append ? requestIdRef.current : ++requestIdRef.current
      if (append) {
        loadingMoreRef.current = true
        setLoadingMore(true)
      } else {
        loadingMoreRef.current = false
        setLoadingMore(false)
        setLoading(true)
        setItems([])
        setTotal(0)
        setError(null)
        setActionError(null)
      }

      try {
        const page = await api.listLibraryImages({
          scope,
          collectionId,
          folderId,
          filters,
          sort,
          offset,
          limit: api.PAGE_SIZE
        })
        if (requestId !== requestIdRef.current) return
        setItems(previous => (append ? [...previous, ...page.items] : page.items))
        setTotal(page.total)
        setError(null)
      } catch (caught) {
        if (requestId !== requestIdRef.current) return
        if (append) setActionError(errorMessage(caught))
        else setError(errorMessage(caught))
      } finally {
        if (append) {
          loadingMoreRef.current = false
          setLoadingMore(false)
        }
        if (requestId === requestIdRef.current) setLoading(false)
      }
    },
    [scope, collectionId, folderId, filters, sort]
  )

  useEffect(() => {
    void loadPage(0, false)
  }, [loadPage, refreshKey])

  // Measure the gallery width so the masonry column count adapts to the window.
  useEffect(() => {
    const element = galleryRef.current
    if (!element) return
    const update = () => setWidth(element.clientWidth)
    update()
    if (typeof ResizeObserver === 'undefined') {
      window.addEventListener('resize', update)
      return () => window.removeEventListener('resize', update)
    }
    const observer = new ResizeObserver(entries => {
      const entry = entries[0]
      if (entry) setWidth(entry.contentRect.width)
    })
    observer.observe(element)
    return () => observer.disconnect()
  }, [])

  const availableWidth = Math.max(120, width - HORIZONTAL_PADDING)
  const columnCount = Math.max(
    1,
    Math.floor((availableWidth + GALLERY_GAP) / (MIN_COLUMN_WIDTH + GALLERY_GAP))
  )

  // Distribute cards into the shortest column using stored dimensions, so the
  // masonry layout is stable before any thumbnail finishes loading.
  const columns = useMemo(() => {
    if (items.length === 0) return [] as GalleryImage[][]
    const columnWidth = (availableWidth - GALLERY_GAP * (columnCount - 1)) / columnCount
    const buckets: GalleryImage[][] = Array.from({ length: columnCount }, () => [])
    const heights = new Array<number>(columnCount).fill(0)
    for (const item of items) {
      const ratio = item.width > 0 && item.height > 0 ? item.height / item.width : 1
      const estimatedHeight = columnWidth * ratio + ESTIMATED_CAPTION_HEIGHT
      let target = 0
      for (let index = 1; index < columnCount; index += 1) {
        if (heights[index] < heights[target]) target = index
      }
      buckets[target].push(item)
      heights[target] += estimatedHeight + GALLERY_GAP
    }
    return buckets
  }, [items, columnCount, availableWidth])

  const hasMore = items.length < total

  const loadMore = useCallback(() => {
    if (loading || loadingMore || !hasMore) return
    void loadPage(items.length, true)
  }, [loading, loadingMore, hasMore, loadPage, items.length])

  useEffect(() => {
    if (!hasMore) return
    const sentinel = sentinelRef.current
    if (!sentinel || typeof IntersectionObserver === 'undefined') return
    const observer = new IntersectionObserver(
      entries => {
        if (entries.some(entry => entry.isIntersecting)) loadMore()
      },
      { rootMargin: '600px 0px' }
    )
    observer.observe(sentinel)
    return () => observer.disconnect()
  }, [hasMore, loadMore])

  useEffect(() => {
    onViewerOpenChange?.(viewerImage !== null)
  }, [viewerImage, onViewerOpenChange])

  useEffect(
    () => () => {
      onViewerOpenChange?.(false)
    },
    [onViewerOpenChange]
  )

  const openViewer = useCallback(
    (imageId: string) => {
      const target = items.find(item => item.id === imageId)
      if (!target) return
      onSelectImage(imageId)
      setViewerImage(target)
    },
    [items, onSelectImage]
  )

  const closeViewer = useCallback(() => {
    const lastId = viewerImage?.id
    setViewerImage(null)
    if (lastId) {
      window.requestAnimationFrame(() => {
        document.querySelector<HTMLElement>(`[data-image-id="${lastId}"]`)?.focus()
      })
    }
  }, [viewerImage])

  const navigateViewer = useCallback(
    (delta: -1 | 1) => {
      if (!viewerImage || items.length === 0) return
      const currentIndex = items.findIndex(item => item.id === viewerImage.id)
      const nextIndex =
        currentIndex < 0
          ? delta > 0
            ? 0
            : items.length - 1
          : (currentIndex + delta + items.length) % items.length
      const next = items[nextIndex]
      onSelectImage(next.id)
      setViewerImage(next)
      if (delta > 0 && nextIndex >= items.length - 3 && hasMore) void loadMore()
    },
    [viewerImage, items, onSelectImage, hasMore, loadMore]
  )

  const applyFavoriteUpdate = useCallback(
    (updated: GalleryImage) => {
      if (scope === 'favorites' && !updated.isFavorite) {
        setItems(previous => previous.filter(item => item.id !== updated.id))
        setTotal(previous => Math.max(0, previous - 1))
        if (viewerImage?.id === updated.id) setViewerImage(null)
        if (selectedImageId === updated.id) onSelectImage(null)
      } else {
        setItems(previous => previous.map(item => (item.id === updated.id ? updated : item)))
        setViewerImage(previous => (previous && previous.id === updated.id ? updated : previous))
      }
    },
    [scope, viewerImage, selectedImageId, onSelectImage]
  )

  const handleToggleFavorite = useCallback(
    async (image: GalleryImage) => {
      setActionError(null)
      try {
        const updated =
          image.kind === 'set'
            ? await api.setImageSetFavorite(image.id, !image.isFavorite)
            : await api.setImageFavorite(image.id, !image.isFavorite)
        applyFavoriteUpdate(updated)
      } catch (caught) {
        setActionError(errorMessage(caught))
      }
    },
    [applyFavoriteUpdate]
  )

  const handleDetailsChanged = useCallback(
    (details: ImageDetails) => {
      const update = (item: GalleryImage): GalleryImage =>
        item.id === details.id
          ? {
              ...item,
              title: details.title,
              filename: details.filename,
              isFavorite: details.isFavorite,
              updatedAt: details.updatedAt
            }
          : item
      setItems(previous => previous.map(update))
      setViewerImage(previous => (previous ? update(previous) : previous))
      onMutated()
      // If a filter/search is active, reload the gallery behind the open
      // viewer so membership reflects the edited metadata. The viewer keeps
      // its snapshot and stays open.
      if (hasActiveFilters) void loadPage(0, false)
    },
    [onMutated, hasActiveFilters, loadPage]
  )

  const handleSetChanged = useCallback(
    (details: ImageSetDetails) => {
      const cover =
        details.images.find(image => image.id === details.coverImageId) ?? details.images[0]
      const update = (item: GalleryImage): GalleryImage =>
        item.id === details.id
          ? {
              ...item,
              title: details.title,
              isFavorite: details.isFavorite,
              updatedAt: details.updatedAt,
              coverImageId: details.coverImageId,
              imageCount: details.images.length,
              ...(cover
                ? {
                    filename: cover.filename,
                    width: cover.width,
                    height: cover.height,
                    aspectRatio: cover.aspectRatio,
                    tone: cover.tone,
                    dominantColor: cover.dominantColor
                  }
                : {})
            }
          : item
      setItems(previous => previous.map(update))
      setViewerImage(previous => {
        if (!previous) return previous
        if (previous.id !== details.id) return previous
        // Keep the active card snapshot in sync without changing viewer state.
        return update(previous)
      })
      onMutated()
      if (hasActiveFilters) void loadPage(0, false)
    },
    [onMutated, hasActiveFilters, loadPage]
  )

  const handleDeleted = useCallback(
    (imageId: string) => {
      setItems(previous => previous.filter(item => item.id !== imageId))
      setTotal(previous => Math.max(0, previous - 1))
      setViewerImage(previous => (previous?.id === imageId ? null : previous))
      onSelectImage(null)
      onMutated()
    },
    [onSelectImage, onMutated]
  )

  const handleSetGone = useCallback(() => {
    setViewerImage(null)
    onSelectImage(null)
    void loadPage(0, false)
    onMutated()
  }, [loadPage, onMutated, onSelectImage])

  const handleMenu = useCallback((image: GalleryImage, x: number, y: number) => {
    setMenu({ image, x, y })
  }, [])

  const handleMoved = useCallback(() => {
    void loadPage(0, false)
    onMutated()
  }, [loadPage, onMutated])

  const menuItems = menu
    ? [
        {
          label: menu.image.isFavorite ? 'Remove from favorites' : 'Add to favorites',
          onSelect: () => void handleToggleFavorite(menu.image)
        },
        {
          label: 'Move to…',
          onSelect: () => setMoveTarget(menu.image)
        },
        ...(menu.image.kind === 'set'
          ? [
              {
                label: 'Rename set…',
                onSelect: () => setRenameTarget(menu.image)
              },
              {
                label: 'Manage set…',
                onSelect: () => setManageTarget(menu.image)
              },
              {
                label: 'Delete set…',
                danger: true,
                onSelect: () => setDeleteSetTarget(menu.image)
              }
            ]
          : [])
      ]
    : []

  const hasSetCards = items.some(item => item.kind === 'set')
  const footerUnit = hasSetCards ? 'item' : 'image'

  return (
    <div className="gallery" ref={galleryRef}>
      {actionError ? (
        <div className="gallery-notice" role="alert">
          <span>{actionError}</span>
          <button
            type="button"
            className="icon-btn"
            aria-label="Dismiss message"
            title="Dismiss"
            onClick={() => setActionError(null)}
          >
            <CloseIcon width={11} height={11} />
          </button>
        </div>
      ) : null}

      {loading ? (
        <div className="gallery-skeleton" role="status" aria-label="Loading images">
          {Array.from({ length: 6 }).map((_, index) => (
            <div className="skeleton-card" key={index} />
          ))}
        </div>
      ) : error ? (
        <div className="empty-state">
          <span className="empty-icon" aria-hidden>
            <ImageIcon width={20} height={20} />
          </span>
          <h2>Could not load images</h2>
          <p>{error}</p>
          <button type="button" className="action-btn" onClick={() => void loadPage(0, false)}>
            Try again
          </button>
        </div>
      ) : items.length === 0 ? (
        emptyState
      ) : (
        <>
          <div
            className="masonry"
            style={{
              gridTemplateColumns: `repeat(${columnCount}, minmax(0, 1fr))`,
              columnGap: `${GALLERY_GAP}px`
            }}
          >
            {columns.map((column, index) => (
              <div
                className="masonry-column"
                key={index}
                style={{ rowGap: `${GALLERY_GAP}px` }}
              >
                {column.map(image => (
                  <ImageCard
                    key={image.id}
                    image={image}
                    selected={selectedImageId === image.id}
                    onSelect={openViewer}
                    onToggleFavorite={handleToggleFavorite}
                    onMenu={handleMenu}
                  />
                ))}
              </div>
            ))}
          </div>

          {loadingMore ? <div className="gallery-end">Loading more…</div> : null}
          {hasMore ? (
            <div className="gallery-more">
              <button type="button" className="ghost-btn" disabled={loadingMore} onClick={loadMore}>
                Load more
              </button>
            </div>
          ) : (
            <div className="gallery-end">
              {total} {footerUnit}
              {total === 1 ? '' : 's'}
            </div>
          )}
          <div ref={sentinelRef} className="gallery-sentinel" aria-hidden />
        </>
      )}

      {menu ? (
        <ContextMenu
          x={menu.x}
          y={menu.y}
          items={menuItems}
          onClose={() => setMenu(null)}
        />
      ) : null}

      {moveTarget ? (
        <MoveImageDialog
          image={moveTarget}
          onClose={() => setMoveTarget(null)}
          onMoved={handleMoved}
        />
      ) : null}

      {renameTarget ? (
        <TextPromptDialog
          title="Rename set"
          label="Set title"
          initialValue={renameTarget.title ?? ''}
          confirmLabel="Rename"
          onClose={() => setRenameTarget(null)}
          onSubmit={async name => {
            const updated = await api.renameImageSet(renameTarget.id, name)
            const update = (item: GalleryImage): GalleryImage =>
              item.id === updated.id
                ? { ...item, title: updated.title, updatedAt: updated.updatedAt }
                : item
            setItems(previous => previous.map(update))
            setViewerImage(previous => (previous ? update(previous) : previous))
            onMutated()
          }}
        />
      ) : null}

      {manageTarget ? (
        <ManageSetDialog
          setId={manageTarget.id}
          onClose={() => setManageTarget(null)}
          onChanged={handleSetChanged}
          onGone={() => {
            setManageTarget(null)
            void loadPage(0, false)
            onMutated()
          }}
          onDeleted={() => {
            const id = manageTarget.id
            setManageTarget(null)
            handleDeleted(id)
          }}
        />
      ) : null}

      {deleteSetTarget ? (
        <ConfirmDialog
          title="Delete set"
          confirmLabel="Delete set"
          danger
          onClose={() => setDeleteSetTarget(null)}
          onConfirm={async () => {
            const id = deleteSetTarget.id
            await api.deleteImageSet(id)
            handleDeleted(id)
          }}
        >
          <p>
            Delete the set <strong>{deleteSetTarget.title?.trim() || 'Untitled set'}</strong> and all{' '}
            {deleteSetTarget.imageCount} images in it?
          </p>
          <p>
            This removes the managed originals, thumbnails, previews and metadata. Files outside OmaMuse
            are never touched. This cannot be undone.
          </p>
        </ConfirmDialog>
      ) : null}

      {viewerImage ? (
        <Viewer
          card={viewerImage}
          canNavigate={items.length > 1}
          onClose={closeViewer}
          onPrev={() => navigateViewer(-1)}
          onNext={() => navigateViewer(1)}
          onFavoriteChanged={applyFavoriteUpdate}
          onDetailsChanged={handleDetailsChanged}
          onSetChanged={handleSetChanged}
          onSetGone={handleSetGone}
          onDeleted={handleDeleted}
        />
      ) : null}
    </div>
  )
}
