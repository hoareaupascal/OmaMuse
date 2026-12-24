/** Follow the active Omarchy theme and configured monospace font.
 *
 *  OmaMuse has no in-app theme picker: the palette arrives from the read-only
 *  Rust adapter and is projected onto the same custom properties the bundled
 *  Tokyo Night fallback defines. When Omarchy is absent, unreadable or gives an
 *  unusable palette, the fallback is used so the window is never unstyled.
 *
 *  While running natively the adapter is polled with a cheap revision string;
 *  the palette and font are only re-fetched when the revision moves or the
 *  window regains focus/visibility.
 */
import { useCallback, useEffect, useRef, useState } from 'react'
import { isNativeBridge } from '../../lib/ipc'
import { readOmarchyFont, readOmarchyPalette, readOmarchyRevision } from './omarchyBridge'
import { applyThemeTokens, tokensFromPalette, type OmarchyPalette, type TokenMap } from './themeTokens'

const POLL_MS = 2500
const FALLBACK_FAMILY = 'JetBrains Mono'

/** JetBrains Mono family names as installed on Omarchy (Nerd Font variant). */
export const FONT_FALLBACK_STACK =
  '"JetBrainsMono Nerd Font", "JetBrainsMono NF", "JetBrains Mono", ui-monospace, monospace'

export interface OmarchyInfo {
  /** True when the active Omarchy palette is being followed. */
  available: boolean
  /** Theme slug, e.g. `omalaunch-dusk`. */
  theme: string | null
  /** `dark` or `light`, derived from the palette. */
  mode: string
}

const NO_OMARCHY: OmarchyInfo = { available: false, theme: null, mode: 'dark' }

function fontStack(family: string | null): string {
  if (!family) return FONT_FALLBACK_STACK
  const escaped = family.replace(/["\\]/g, '\\$&')
  return `"${escaped}", ${FONT_FALLBACK_STACK}`
}

export function useTheme() {
  const [tokens, setTokens] = useState<TokenMap | null>(null)
  const [omarchy, setOmarchy] = useState<OmarchyInfo>(NO_OMARCHY)
  /** The active palette is a light one, so native controls must match it. */
  const [paletteIsLight, setPaletteIsLight] = useState(false)
  const [fontFamily, setFontFamily] = useState<string | null>(null)

  /** Revision of the palette currently on screen, for cheap change detection. */
  const revision = useRef<string | null>(null)

  const adopt = useCallback((palette: OmarchyPalette | null) => {
    const nextTokens = tokensFromPalette(palette)
    revision.current = palette?.revision ?? null
    setTokens(nextTokens)
    if (nextTokens && palette) {
      setOmarchy({ available: true, theme: palette.theme, mode: palette.mode })
      setPaletteIsLight(palette.mode === 'light')
    } else {
      setOmarchy(NO_OMARCHY)
      setPaletteIsLight(false)
    }
  }, [])

  useEffect(() => {
    if (!isNativeBridge()) {
      setTokens(null)
      setOmarchy(NO_OMARCHY)
      setPaletteIsLight(false)
      setFontFamily(null)
      revision.current = null
      return
    }

    let cancelled = false

    const load = async () => {
      const [palette, font] = await Promise.all([readOmarchyPalette(), readOmarchyFont()])
      if (cancelled) return
      adopt(palette)
      setFontFamily(font)
    }

    void load()

    const timer = window.setInterval(() => {
      void (async () => {
        const current = await readOmarchyRevision()
        if (cancelled || current === null || current === revision.current) return
        await load()
      })()
    }, POLL_MS)

    const refresh = () => void load()
    window.addEventListener('focus', refresh)
    document.addEventListener('visibilitychange', refresh)

    return () => {
      cancelled = true
      window.clearInterval(timer)
      window.removeEventListener('focus', refresh)
      document.removeEventListener('visibilitychange', refresh)
    }
  }, [adopt])

  // Paint: Omarchy tokens while available, otherwise the bundled Tokyo Night
  // fallback. A failed Omarchy read is exactly the fallback path.
  useEffect(() => {
    const root = document.documentElement
    applyThemeTokens(tokens)
    root.dataset.theme = tokens ? 'omarchy' : 'tokyo-night'
    root.style.colorScheme = tokens && paletteIsLight ? 'light' : 'dark'
    root.style.setProperty('--font-primary', fontStack(fontFamily))
  }, [tokens, paletteIsLight, fontFamily])

  return { omarchy, fontFamily: fontFamily ?? FALLBACK_FAMILY }
}
