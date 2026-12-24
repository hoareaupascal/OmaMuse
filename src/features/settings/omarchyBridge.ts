/** Bridge to the Rust Omarchy adapter (`src-tauri/src/omarchy.rs`).
 *
 *  In the Tauri window these call read-only commands. In a plain browser
 *  (`npm run dev`) there is no IPC, so every call resolves to `null` and the
 *  app falls back to the bundled Tokyo Night palette and font stack. Nothing
 *  here can throw at the caller.
 */
import { invokeCommand } from '../../lib/ipc'
import type { OmarchyPalette } from './themeTokens'

/** The active Omarchy palette, or null when it cannot be read. */
export async function readOmarchyPalette(): Promise<OmarchyPalette | null> {
  const palette = await invokeCommand<OmarchyPalette>('omarchy_palette')
  if (!palette?.available) return null
  return palette
}

/** Cheap change token: poll this, not the palette. */
export async function readOmarchyRevision(): Promise<string | null> {
  return invokeCommand<string>('omarchy_theme_revision')
}

/** The configured Omarchy monospace family, resolved via fontconfig. */
export async function readOmarchyFont(): Promise<string | null> {
  const family = await invokeCommand<string>('omarchy_font')
  return typeof family === 'string' && family.trim() ? family.trim() : null
}
