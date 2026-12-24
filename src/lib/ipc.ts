/** Thin wrapper over Tauri's IPC bridge.
 *
 *  In a plain browser (`npm run dev`) there is no bridge, so `invoke` resolves to
 *  `null` and each caller decides what that means — the app behaves like a
 *  non-native environment rather than crashing. Every call is also failure-safe:
 *  nothing here can throw at the caller.
 */

/** True when the WebView exposes Tauri's IPC bridge. */
export function isNativeBridge(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

/** Calls a native command. Returns null outside Tauri or when the command fails. */
export async function invokeCommand<T>(command: string, args?: Record<string, unknown>): Promise<T | null> {
  if (!isNativeBridge()) return null
  try {
    const { invoke } = await import('@tauri-apps/api/core')
    return await invoke<T>(command, args)
  } catch {
    return null
  }
}

/** Like `invokeCommand`, but surfaces the command's error message instead of
 *  swallowing it. Native commands reject with a user-facing string by contract. */
export async function invokeCommandOrThrow<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (!isNativeBridge()) {
    throw new Error('This feature needs the desktop app — it runs through the native layer.')
  }
  const { invoke } = await import('@tauri-apps/api/core')
  return await invoke<T>(command, args)
}
