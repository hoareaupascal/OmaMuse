import { memo, useState, type MouseEvent } from 'react'
import { HeartIcon, ImageIcon, MoreIcon, SetIcon } from '../../components/Icons'
import { imageUrl } from '../../lib/imageUrl'
import type { GalleryImage } from './types'

interface ImageCardProps {
  image: GalleryImage
  selected: boolean
  onSelect: (imageId: string) => void
  onToggleFavorite: (image: GalleryImage) => Promise<void> | void
  onMenu: (image: GalleryImage, x: number, y: number) => void
}

export const ImageCard = memo(function ImageCard({
  image,
  selected,
  onSelect,
  onToggleFavorite,
  onMenu
}: ImageCardProps) {
  const [failed, setFailed] = useState(false)
  const isSet = image.kind === 'set'
  const title = image.title?.trim() || (isSet ? 'Untitled set' : image.filename)
  const meta = isSet
    ? `${image.imageCount} images${image.dominantColor ? ` · ${image.dominantColor.toUpperCase()}` : ''}`
    : `${image.width}×${image.height}${image.dominantColor ? ` · ${image.dominantColor.toUpperCase()}` : ''}`
  const openLabel = isSet
    ? `Open image set ${title} (${image.imageCount} images)`
    : `Open ${title}`

  const handleContextMenu = (event: MouseEvent) => {
    event.preventDefault()
    onMenu(image, event.clientX, event.clientY)
  }

  return (
    <article
      className="card"
      data-kind={image.kind}
      data-selected={selected || undefined}
      data-favorite={image.isFavorite || undefined}
      onContextMenu={handleContextMenu}
    >
      <button
        type="button"
        className="card-open"
        data-image-id={image.id}
        aria-label={openLabel}
        aria-pressed={selected}
        onClick={() => onSelect(image.id)}
      >
        <div className="card-media" style={{ aspectRatio: `${image.width} / ${image.height}` }}>
          {failed ? (
            <span className="card-fallback" aria-hidden>
              <ImageIcon width={22} height={22} />
            </span>
          ) : (
            <img
              className="card-image"
              src={imageUrl(image.coverImageId, 'thumb')}
              alt=""
              loading="lazy"
              decoding="async"
              width={image.width}
              height={image.height}
              onError={() => setFailed(true)}
            />
          )}
          {image.tone !== 'unknown' ? <span className="card-badge">{image.tone}</span> : null}
          {isSet ? (
            <span className="card-set-badge" title={`${image.imageCount} images in set`}>
              <SetIcon width={11} height={11} />
              <span>{image.imageCount}</span>
            </span>
          ) : null}
        </div>
        <div className="card-caption">
          <span className="card-title" title={title}>
            {title}
          </span>
          <span className="card-meta">{meta}</span>
        </div>
      </button>

      <div className="card-actions">
        <button
          type="button"
          className="card-action"
          data-on={image.isFavorite || undefined}
          title={image.isFavorite ? 'Remove favorite' : 'Add favorite'}
          aria-label={image.isFavorite ? `Remove ${title} from favorites` : `Add ${title} to favorites`}
          aria-pressed={image.isFavorite}
          onClick={event => {
            event.stopPropagation()
            void onToggleFavorite(image)
          }}
        >
          <HeartIcon width={13} height={13} filled={image.isFavorite} />
        </button>
        <button
          type="button"
          className="card-action"
          title="Image actions"
          aria-label={`Actions for ${title}`}
          onClick={event => {
            event.stopPropagation()
            const rect = event.currentTarget.getBoundingClientRect()
            onMenu(image, rect.right, rect.bottom + 2)
          }}
        >
          <MoreIcon width={13} height={13} />
        </button>
      </div>
    </article>
  )
})
