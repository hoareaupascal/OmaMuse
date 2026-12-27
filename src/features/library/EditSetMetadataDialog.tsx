import { useEffect, useState, type FormEvent } from 'react'
import { Dialog } from '../../components/Dialog'
import * as api from './api'
import type { ImageSetDetails, TagListEntry } from './types'

interface EditSetMetadataDialogProps {
  set: ImageSetDetails
  onClose: () => void
  onSaved: (set: ImageSetDetails) => void
}

/** Edits shared metadata stored once on the image set. */
export function EditSetMetadataDialog({ set, onClose, onSaved }: EditSetMetadataDialogProps) {
  const [title, setTitle] = useState(set.title ?? '')
  const [description, setDescription] = useState(set.description ?? '')
  const [visualTheme, setVisualTheme] = useState(set.visualTheme ?? '')
  const [designScheme, setDesignScheme] = useState(set.designScheme ?? '')
  const [tags, setTags] = useState(set.tags.map(tag => tag.name).join(', '))
  const [submitting, setSubmitting] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [allTags, setAllTags] = useState<TagListEntry[]>([])

  useEffect(() => {
    let cancelled = false
    api
      .listTags()
      .then(next => {
        if (!cancelled) setAllTags(next)
      })
      .catch(() => {
        // Suggestions are optional; the comma-separated input still works.
      })
    return () => {
      cancelled = true
    }
  }, [])

  const currentTagNames = tags
    .split(',')
    .map(tag => tag.trim().toLowerCase())
    .filter(Boolean)

  const toggleTag = (name: string) => {
    const items = tags
      .split(',')
      .map(tag => tag.trim())
      .filter(Boolean)
    const exists = items.some(tag => tag.toLowerCase() === name.toLowerCase())
    const next = exists
      ? items.filter(tag => tag.toLowerCase() !== name.toLowerCase())
      : [...items, name]
    setTags(next.join(', '))
  }

  const handleSubmit = async (event: FormEvent) => {
    event.preventDefault()
    setSubmitting(true)
    setError(null)
    try {
      const tagList = tags
        .split(',')
        .map(tag => tag.trim())
        .filter(Boolean)
      const updated = await api.updateImageSetDetails(set.id, {
        title: title.trim() || null,
        description: description.trim() || null,
        visualTheme: visualTheme.trim() || null,
        designScheme: designScheme.trim() || null,
        tags: tagList
      })
      onSaved(updated)
      onClose()
    } catch (caught) {
      setError(caught instanceof Error ? caught.message : String(caught))
    } finally {
      setSubmitting(false)
    }
  }

  return (
    <Dialog
      title="Edit set metadata"
      onClose={onClose}
      footer={
        <>
          <button type="button" className="ghost-btn" onClick={onClose} disabled={submitting}>
            Cancel
          </button>
          <button type="submit" form="edit-set-metadata-form" className="action-btn" disabled={submitting}>
            {submitting ? 'Saving…' : 'Save'}
          </button>
        </>
      }
    >
      <form id="edit-set-metadata-form" className="dialog-form" onSubmit={handleSubmit}>
        <p className="dialog-note">
          These fields are shared by all {set.images.length} images in this set.
        </p>
        <label className="field">
          <span className="field-label">Set title</span>
          <input
            className="text-input"
            data-autofocus
            value={title}
            onChange={event => setTitle(event.target.value)}
            disabled={submitting}
            maxLength={200}
            autoComplete="off"
          />
        </label>
        <label className="field">
          <span className="field-label">Description</span>
          <textarea
            className="text-input dialog-textarea"
            value={description}
            onChange={event => setDescription(event.target.value)}
            disabled={submitting}
            rows={3}
            maxLength={4000}
          />
        </label>
        <div className="field-row">
          <label className="field">
            <span className="field-label">Visual theme</span>
            <input
              className="text-input"
              value={visualTheme}
              onChange={event => setVisualTheme(event.target.value)}
              disabled={submitting}
              maxLength={120}
              autoComplete="off"
            />
          </label>
          <label className="field">
            <span className="field-label">Design scheme</span>
            <input
              className="text-input"
              value={designScheme}
              onChange={event => setDesignScheme(event.target.value)}
              disabled={submitting}
              maxLength={120}
              autoComplete="off"
            />
          </label>
        </div>
        <label className="field">
          <span className="field-label">Tags</span>
          <input
            className="text-input"
            value={tags}
            onChange={event => setTags(event.target.value)}
            disabled={submitting}
            placeholder="Minimalist, Dark UI, Warm"
            autoComplete="off"
            maxLength={500}
          />
          <span className="field-hint">
            Separate tags with commas. Existing tags are reused case-insensitively; new tags are created.
          </span>
        </label>
        {allTags.length > 0 ? (
          <div className="field">
            <span className="field-label">Existing tags</span>
            <div className="tag-suggestions">
              {allTags.map(tag => {
                const active = currentTagNames.includes(tag.name.toLowerCase())
                return (
                  <button
                    key={tag.id}
                    type="button"
                    className="tag-suggestion"
                    data-active={active || undefined}
                    aria-pressed={active}
                    onClick={() => toggleTag(tag.name)}
                  >
                    {tag.name}
                  </button>
                )
              })}
            </div>
          </div>
        ) : null}
        {error ? (
          <p className="dialog-error" role="alert">
            {error}
          </p>
        ) : null}
      </form>
    </Dialog>
  )
}
