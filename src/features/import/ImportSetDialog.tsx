import { useState, type FormEvent } from 'react'
import { Dialog } from '../../components/Dialog'

interface ImportSetDialogProps {
  paths: string[]
  onConfirm: (title: string | null) => void
  onClose: () => void
}

function basename(path: string): string {
  const pieces = path.split(/[/\\]/)
  return pieces[pieces.length - 1] || path
}

/** Optional title prompt shown when more than one file is selected. */
export function ImportSetDialog({ paths, onConfirm, onClose }: ImportSetDialogProps) {
  const [title, setTitle] = useState('')
  const count = paths.length

  const handleSubmit = (event: FormEvent) => {
    event.preventDefault()
    onConfirm(title.trim() || null)
  }

  return (
    <Dialog
      title="Import image set"
      onClose={onClose}
      footer={
        <>
          <button type="button" className="ghost-btn" onClick={onClose}>
            Cancel
          </button>
          <button type="submit" form="import-set-form" className="action-btn">
            Import {count} images as set
          </button>
        </>
      }
    >
      <form id="import-set-form" className="dialog-form" onSubmit={handleSubmit}>
        <p className="dialog-note">
          <strong>{count} files selected.</strong> They will be imported as one image set in selection
          order. The first image becomes the default cover.
        </p>
        <ul className="import-set-list">
          {paths.slice(0, 6).map((path, index) => (
            <li key={`${path}-${index}`} title={path}>
              {basename(path)}
            </li>
          ))}
          {count > 6 ? <li className="import-set-more">+{count - 6} more files</li> : null}
        </ul>
        <label className="field">
          <span className="field-label">Set title (optional)</span>
          <input
            className="text-input"
            data-autofocus
            value={title}
            onChange={event => setTitle(event.target.value)}
            placeholder="e.g. Living Room References"
            autoComplete="off"
            maxLength={120}
          />
        </label>
      </form>
    </Dialog>
  )
}
