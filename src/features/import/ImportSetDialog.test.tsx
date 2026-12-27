import { renderToStaticMarkup } from 'react-dom/server'
import { describe, expect, it } from 'vitest'
import { ImportSetDialog } from './ImportSetDialog'

describe('ImportSetDialog', () => {
  it('shows the selection count, file list and optional title field', () => {
    const markdown = renderToStaticMarkup(
      <ImportSetDialog
        paths={['/tmp/a.png', '/tmp/b.png', '/tmp/c.png']}
        onConfirm={() => {}}
        onClose={() => {}}
      />
    )
    expect(markdown).toContain('Import image set')
    expect(markdown).toContain('3 files selected')
    expect(markdown).toContain('one image set in selection order')
    expect(markdown).toContain('a.png')
    expect(markdown).toContain('b.png')
    expect(markdown).toContain('c.png')
    expect(markdown).toContain('Set title (optional)')
    expect(markdown).toContain('Import 3 images as set')
  })

  it('collapses long selections into a remaining count', () => {
    const paths = Array.from({ length: 9 }, (_, index) => `/tmp/img-${index}.png`)
    const markup = renderToStaticMarkup(
      <ImportSetDialog paths={paths} onConfirm={() => {}} onClose={() => {}} />
    )
    expect(markup).toContain('9 files selected')
    expect(markup).toContain('+3 more files')
    expect(markup).toContain('Import 9 images as set')
  })
})
