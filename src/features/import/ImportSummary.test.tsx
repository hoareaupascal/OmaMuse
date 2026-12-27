import { renderToStaticMarkup } from 'react-dom/server'
import { describe, expect, it } from 'vitest'
import { ImportSummary } from './ImportSummary'
import type { ImportReport } from './types'

const report: ImportReport = {
  total: 3,
  imported: 1,
  duplicatesSkipped: 1,
  failed: 1,
  items: [
    {
      sourcePath: '/tmp/photo.png',
      filename: 'photo.png',
      status: 'imported',
      imageId: 'abcdef12-3456-7890-aaaa-bbbbbbbbbbbb',
      existingImageId: null,
      message: null
    },
    {
      sourcePath: '/tmp/copy.png',
      filename: 'copy.png',
      status: 'duplicate',
      imageId: null,
      existingImageId: '12345678-1234-1234-1234-1234567890ab',
      message: 'Duplicate of an existing image; skipped'
    },
    {
      sourcePath: '/tmp/broken.png',
      filename: 'broken.png',
      status: 'failed',
      imageId: null,
      existingImageId: null,
      message: 'image error: failed to decode image'
    }
  ]
}

describe('ImportSummary', () => {
  it('renders nothing when there is no report or error', () => {
    expect(renderToStaticMarkup(<ImportSummary report={null} error={null} onDismiss={() => {}} />)).toBe('')
  })

  it('renders counts and per-item statuses', () => {
    const markup = renderToStaticMarkup(
      <ImportSummary report={report} error={null} onDismiss={() => {}} />
    )
    expect(markup).toContain('Import complete')
    expect(markup).toContain('1 imported')
    expect(markup).toContain('1 duplicates skipped')
    expect(markup).toContain('1 failed')
    expect(markup).toContain('photo.png')
    expect(markup).toContain('ID abcdef12')
    expect(markup).toContain('copy.png')
    expect(markup).toContain('Existing 12345678')
    expect(markup).toContain('broken.png')
    expect(markup).toContain('failed to decode image')
    expect(markup).toContain('data-status="imported"')
    expect(markup).toContain('data-status="duplicate"')
    expect(markup).toContain('data-status="failed"')
  })

  it('renders import-level errors', () => {
    const markup = renderToStaticMarkup(
      <ImportSummary report={null} error="Importing needs the OmaMuse desktop window." onDismiss={() => {}} />
    )
    expect(markup).toContain('Import failed')
    expect(markup).toContain('Importing needs the OmaMuse desktop window.')
  })

  it('mentions when a multi-file import was saved as an image set', () => {
    const markup = renderToStaticMarkup(
      <ImportSummary
        report={{ ...report, setId: 'set-1234' }}
        error={null}
        onDismiss={() => {}}
      />
    )
    expect(markup).toContain('image set created')
  })
})
