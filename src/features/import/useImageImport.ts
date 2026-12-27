import { useCallback, useEffect, useRef, useState } from 'react'
import { invokeCommandOrThrow, isNativeBridge } from '../../lib/ipc'
import type { ImportReport } from './types'

const IMAGE_EXTENSIONS = ['jpg', 'jpeg', 'png', 'webp', 'gif']

/** File picker and drag-and-drop image importing with a batch report.
 *
 *  A single selected file imports immediately with the original single-image
 *  behavior. Multiple selected files are held as a pending selection so the
 *  user can optionally title the new image set before importing. */
export function useImageImport() {
  const [report, setReport] = useState<ImportReport | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [importing, setImporting] = useState(false)
  const [dragActive, setDragActive] = useState(false)
  const [pendingPaths, setPendingPaths] = useState<string[] | null>(null)
  const importingRef = useRef(false)

  const importPaths = useCallback(async (paths: string[], setTitle: string | null = null) => {
    if (paths.length === 0 || importingRef.current) return
    importingRef.current = true
    setImporting(true)
    setError(null)
    try {
      const next = await invokeCommandOrThrow<ImportReport>('import_images', {
        paths,
        collectionId: null,
        setTitle
      })
      setReport(next)
    } catch (caught) {
      setError(caught instanceof Error ? caught.message : String(caught))
    } finally {
      importingRef.current = false
      setImporting(false)
    }
  }, [])

  const beginImport = useCallback(
    (paths: string[]) => {
      if (paths.length === 0 || importingRef.current) return
      if (paths.length > 1) {
        setError(null)
        setPendingPaths(paths)
        return
      }
      void importPaths(paths, null)
    },
    [importPaths]
  )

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
      beginImport(paths)
    } catch (caught) {
      setError(caught instanceof Error ? caught.message : String(caught))
    }
  }, [beginImport])

  const confirmPendingSetImport = useCallback(
    (title: string | null) => {
      const paths = pendingPaths
      setPendingPaths(null)
      if (!paths) return
      const trimmed = title?.trim() ? title.trim() : null
      void importPaths(paths, trimmed)
    },
    [pendingPaths, importPaths]
  )

  const cancelPendingSetImport = useCallback(() => setPendingPaths(null), [])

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
            beginImport(payload.paths)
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
  }, [beginImport])

  const clearReport = useCallback(() => {
    setReport(null)
    setError(null)
  }, [])

  return {
    report,
    error,
    importing,
    dragActive,
    pendingPaths,
    pickImages,
    importPaths,
    beginImport,
    confirmPendingSetImport,
    cancelPendingSetImport,
    clearReport
  }
}
