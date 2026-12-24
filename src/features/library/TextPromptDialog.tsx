import { useState, type FormEvent } from 'react'
import { Dialog } from '../../components/Dialog'

interface TextPromptDialogProps {
  title: string
  label: string
  initialValue?: string
  placeholder?: string
  confirmLabel?: string
  onSubmit: (value: string) => Promise<void>
  onClose: () => void
}

export function TextPromptDialog({
  title,
  label,
  initialValue = '',
  placeholder,
  confirmLabel = 'Save',
  onSubmit,
  onClose
}: TextPromptDialogProps) {
  const [value, setValue] = useState(initialValue)
  const [error, setError] = useState<string | null>(null)
  const [submitting, setSubmitting] = useState(false)

  const handleSubmit = async (event: FormEvent) => {
    event.preventDefault()
    const trimmed = value.trim()
    if (!trimmed) {
      setError(`${label} must not be empty.`)
      return
    }
    setSubmitting(true)
    setError(null)
    try {
      await onSubmit(trimmed)
      onClose()
    } catch (caught) {
      setError(caught instanceof Error ? caught.message : String(caught))
    } finally {
      setSubmitting(false)
    }
  }

  return (
    <Dialog
      title={title}
      onClose={onClose}
      footer={
        <>
          <button type="button" className="ghost-btn" onClick={onClose} disabled={submitting}>
            Cancel
          </button>
          <button type="submit" form="prompt-form" className="action-btn" disabled={submitting}>
            {submitting ? 'Saving…' : confirmLabel}
          </button>
        </>
      }
    >
      <form id="prompt-form" className="dialog-form" onSubmit={handleSubmit}>
        <label className="field">
          <span className="field-label">{label}</span>
          <input
            className="text-input"
            data-autofocus
            value={value}
            onChange={event => setValue(event.target.value)}
            placeholder={placeholder}
            disabled={submitting}
            autoComplete="off"
            maxLength={120}
          />
        </label>
        {error ? (
          <p className="dialog-error" role="alert">
            {error}
          </p>
        ) : null}
      </form>
    </Dialog>
  )
}
