import { CloseIcon } from '../../components/Icons'
import type { ImportReport } from './types'

interface ImportSummaryProps {
  report: ImportReport | null
  error: string | null
  onDismiss: () => void
}

function shortId(id: string): string {
  return id.slice(0, 8)
}

export function ImportSummary({ report, error, onDismiss }: ImportSummaryProps) {
  if (!report && !error) return null

  return (
    <section className="import-panel" aria-live="polite" role="status">
      <div className="import-panel-head">
        <div className="import-panel-title">
          {error ? (
            <span className="import-badge import-badge-bad">Import failed</span>
          ) : report ? (
            <span className="import-badge import-badge-ok">Import complete</span>
          ) : null}
          {report && !error ? (
            <span className="import-counts">
              {report.imported} imported
              {report.duplicatesSkipped > 0 ? ` · ${report.duplicatesSkipped} duplicates skipped` : ''}
              {report.failed > 0 ? ` · ${report.failed} failed` : ''}
              {report.setId ? ' · image set created' : ''}
            </span>
          ) : null}
        </div>
        <button
          type="button"
          className="icon-btn"
          aria-label="Dismiss import summary"
          title="Dismiss"
          onClick={onDismiss}
        >
          <CloseIcon width={12} height={12} />
        </button>
      </div>

      {error ? <p className="import-error">{error}</p> : null}

      {report && report.items.length > 0 ? (
        <ul className="import-items">
          {report.items.map((item, index) => (
            <li key={`${item.sourcePath}-${index}`} className="import-item" data-status={item.status}>
              <span className="import-item-status">{item.status}</span>
              <span className="import-item-name" title={item.sourcePath}>
                {item.filename || item.sourcePath}
              </span>
              <span className="import-item-detail">
                {item.status === 'imported' && item.imageId ? `ID ${shortId(item.imageId)}` : null}
                {item.status === 'duplicate' && item.existingImageId
                  ? `Existing ${shortId(item.existingImageId)}`
                  : null}
                {item.status === 'failed' && item.message ? item.message : null}
              </span>
            </li>
          ))}
        </ul>
      ) : null}
    </section>
  )
}
