/** Palette → token translation for themes read from Omarchy.
 *
 *  Reused from Omaflix's verified theme layer. The Omarchy adapter hands over
 *  only the semantic palette (`background`, `foreground`, `accent`, …); this
 *  module projects it onto the same custom properties the bundled Tokyo Night
 *  fallback defines, so no component needs to know where a colour came from.
 *
 *  Where Omarchy has no equivalent — the three surface elevations, borders and
 *  the muted second tier — the value is mixed from the palette rather than
 *  invented, so every derived colour still comes from the user's theme.
 *
 *  Everything here is pure: no DOM, no Tauri, no I/O.
 */

export interface OmarchyPalette {
  available: boolean
  /** Theme slug as Omarchy records it, e.g. `omalaunch-dusk`. */
  theme: string | null
  mode: string
  revision: string
  source: string
  colors: Record<string, string>
}

export type TokenMap = Record<string, string>

/** Every custom property this module may set, so a switch can be reversed. */
export const TOKEN_NAMES = [
  '--bg',
  '--bg-deep',
  '--surface',
  '--surface-2',
  '--surface-hover',
  '--text',
  '--text-dim',
  '--muted',
  '--muted-2',
  '--border',
  '--border-strong',
  '--accent',
  '--accent-2',
  '--accent-soft',
  '--focus',
  '--ok',
  '--warn',
  '--bad',
  '--brand-bg',
  '--shadow'
] as const

function hexToRgb(hex: string): [number, number, number] | null {
  const value = hex.trim().replace(/^#/, '')
  if (!/^[0-9a-f]{6}$/i.test(value)) return null
  return [
    Number.parseInt(value.slice(0, 2), 16),
    Number.parseInt(value.slice(2, 4), 16),
    Number.parseInt(value.slice(4, 6), 16)
  ]
}

function rgbToHex(rgb: [number, number, number]): string {
  return `#${rgb.map(channel => Math.max(0, Math.min(255, Math.round(channel))).toString(16).padStart(2, '0')).join('')}`
}

/** Linear blend in sRGB space. `amount` is how far `to` is reached (0–1). */
export function mix(from: string, to: string, amount: number): string | null {
  const a = hexToRgb(from)
  const b = hexToRgb(to)
  if (!a || !b) return null
  const clamped = Math.max(0, Math.min(1, amount))
  return rgbToHex([
    a[0] + (b[0] - a[0]) * clamped,
    a[1] + (b[1] - a[1]) * clamped,
    a[2] + (b[2] - a[2]) * clamped
  ])
}

function alpha(hex: string, opacity: number): string | null {
  const rgb = hexToRgb(hex)
  if (!rgb) return null
  return `rgb(${rgb[0]} ${rgb[1]} ${rgb[2]} / ${opacity})`
}

/** WCAG relative luminance, used to keep text readable if a theme is unusual. */
export function luminance(hex: string): number | null {
  const rgb = hexToRgb(hex)
  if (!rgb) return null
  const [r, g, b] = rgb.map(channel => {
    const c = channel / 255
    return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4
  })
  return 0.2126 * r + 0.7152 * g + 0.0722 * b
}

export function contrastRatio(foreground: string, background: string): number | null {
  const fgLuma = luminance(foreground)
  const bgLuma = luminance(background)
  if (fgLuma === null || bgLuma === null) return null
  return (Math.max(fgLuma, bgLuma) + 0.05) / (Math.min(fgLuma, bgLuma) + 0.05)
}

/** Lift a low-contrast muted color toward the foreground until it is readable
 *  on the main and deep surfaces, keeping the hue derived from the palette. */
function ensureReadableMuted(muted: string, foreground: string, backgrounds: string[]): string {
  const isReadable = (candidate: string) =>
    backgrounds.every(background => {
      const ratio = contrastRatio(candidate, background)
      return ratio === null || ratio >= 3
    })
  if (isReadable(muted)) return muted
  for (let step = 1; step <= 5; step += 1) {
    const candidate = mix(muted, foreground, step * 0.15)
    if (candidate && isReadable(candidate)) return candidate
  }
  return mix(muted, foreground, 0.75) ?? foreground
}

/** The palette in force, or null when it cannot describe a theme. */
export function tokensFromPalette(palette: OmarchyPalette | null): TokenMap | null {
  if (!palette?.available) return null

  const colors = palette.colors
  const bg = colors.background
  const fg = colors.foreground
  if (!hexToRgb(bg ?? '') || !hexToRgb(fg ?? '')) return null

  const black = '#000000'
  const surfaceBase = colors.lighter_background ?? mix(bg, fg, 0.07) ?? bg
  const accent = colors.accent ?? colors.cyan ?? colors.blue ?? fg
  const bgDeep = colors.darker_background ?? colors.dark_background ?? mix(bg, black, 0.2) ?? bg
  const baseMuted = colors.muted ?? mix(fg, bg, 0.45) ?? fg
  const muted = ensureReadableMuted(baseMuted, fg, [bg, bgDeep])

  const tokens: TokenMap = {
    '--bg': bg,
    '--bg-deep': bgDeep,
    '--surface': surfaceBase,
    '--surface-2': mix(surfaceBase, fg, 0.08) ?? surfaceBase,
    '--surface-hover': mix(surfaceBase, fg, 0.14) ?? surfaceBase,

    '--text': fg,
    '--text-dim': colors.light_foreground ?? mix(fg, bg, 0.15) ?? fg,
    '--muted': muted,
    '--muted-2': mix(muted, fg, 0.3) ?? muted,

    '--border': mix(bg, fg, 0.18) ?? fg,
    '--border-strong': mix(bg, fg, 0.3) ?? fg,

    '--accent': accent,
    '--accent-2': colors.magenta ?? accent,
    '--accent-soft': alpha(accent, 0.14) ?? accent,
    '--focus': colors.cyan ?? accent,

    '--ok': colors.green ?? fg,
    '--warn': colors.yellow ?? colors.orange ?? fg,
    '--bad': colors.red ?? fg,

    '--brand-bg': colors.darker_background ?? mix(bg, black, 0.5) ?? bg,
    '--shadow': 'rgb(0 0 0 / 0.45)'
  }

  // A palette that leaves body text unreadable on its own background is not
  // usable; refuse it so the caller falls back to the bundled theme.
  const contrast = contrastRatio(fg, bg) ?? 0
  if (contrast < 3) return null

  return tokens
}

/** Apply a token map to the document, or clear the ones this module owns. */
export function applyThemeTokens(tokens: TokenMap | null): void {
  if (typeof document === 'undefined') return
  const root = document.documentElement
  for (const name of TOKEN_NAMES) {
    const value = tokens?.[name]
    if (value) {
      root.style.setProperty(name, value)
    } else {
      root.style.removeProperty(name)
    }
  }
}
