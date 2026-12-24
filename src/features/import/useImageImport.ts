import { useCallback, useEffect, useRef, useState } from 'react'
import { invokeCommandOrThrow, isNativeBridge } from '../../lib/ipc'
import type { ImportReport } from './types'

const IMAGE_EXTENSIONS = ['jpg', 'jpeg', 'png', 'webp', 'gif']

/** File picker and drag-and-drop image importing with a batch report. */
export function useImageImport() {
  const [report, setReport] = useState<ImportReport | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [importing, setImporting] = useState(false)
  const [dragActive, setDragActive] = useState(false)
  const importingRef = useRef(false)

  const importPaths = useCallback(async (paths: string[]) => {
    if (paths.length === 0 || importingRef.current) return
    importingRef.current = true
    setImporting(true)
    setError(null)
    try {
      const next = await invokeCommandOrThrow<ImportReport>('import_images', {
        paths,
        collectionId: null
      })
      setReport(next)
    } catch (caught) {
      setError(caught instanceof Error ? caught.message : String(caught))
    } finally {
      importingRef.current = false
      setImporting(false)
    }
  }, [])

  const pickImages = useCallback(async () => {
    if (!isNativeBridge()) {
      setError('Importing needs the OmaMuse desktop window. Run npm run desktop.')
      return
    }
    if (importingRef.current) return
    try {
      const { open } = await import('@tauri-apps/plugin-dialog')
      const selected = await open({
        title: 'Import images',
        multiple: true,
        filters: [{ name: 'Images', extensions: IMAGE_EXTENSIONS }]
      })
      if (!selected) return
      const paths = Array.isArray(selected) ? selected : [selected]
      await importPaths(paths)
    } catch (caught) {
      setError(caught instanceof Error ? caught.message : String(caught))
    }
  }, [importPaths])

  useEffect(() => {
    if (!isNativeBridge()) return
    let disposed = false
    let unlisten: (() => void) | null = null

    void (async () => {
      try {
        const { getCurrentWebview } = await import('@tauri-apps/api/webview')
        const stop = await getCurrentWebview().onDragDropEvent(event => {
          const payload = event.payload
          if (payload.type === 'enter' || payload.type === 'over') {
            setDragActive(true)
          } else if (payload.type === 'leave') {
            setDragActive(false)
          } else if (payload.type === 'drop') {
            setDragActive(false)
            void importPaths(payload.paths)
          }
        })
        if (disposed) stop()
        else unlisten = stop
      } catch {
        // Drag and drop is unavailable outside Tauri or if listener setup fails.
      }
    })()

    return () => {
      disposed = true
      unlisten?.()
    }
  }, [importPaths])

  const clearReport = useCallback(() => {
    setReport(null)
    setError(null)
  }, [])

  return { report, error, importing, dragActive, pickImages, importPaths, clearReport }
}
