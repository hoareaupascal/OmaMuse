import { describe, expect, it } from 'vitest'
import {
  applyThemeTokens,
  contrastRatio,
  mix,
  tokensFromPalette,
  type OmarchyPalette
} from './themeTokens'

function palette(colors: Record<string, string>): OmarchyPalette {
  return {
    available: true,
    theme: 'fixture',
    mode: 'dark',
    revision: 'fixture',
    source: 'file',
    colors
  }
}

describe('themeTokens', () => {
  it('mixes colors in sRGB and rejects invalid input', () => {
    expect(mix('#000000', '#ffffff', 0.5)).toBe('#808080')
    expect(mix('not-a-color', '#ffffff', 0.5)).toBeNull()
  })

  it('maps a dark Omarchy palette onto the shared token names', () => {
    const tokens = tokensFromPalette(
      palette({
        background: '#0e1720',
        foreground: '#d5ceb1',
        accent: '#8fb1d7',
        muted: '#5f6469',
        red: '#d19c8d',
        green: '#a7c8a5',
        yellow: '#c8cd94'
      })
    )
    expect(tokens).not.toBeNull()
    expect(tokens?.['--bg']).toBe('#0e1720')
    expect(tokens?.['--text']).toBe('#d5ceb1')
    expect(tokens?.['--accent']).toBe('#8fb1d7')
    expect(tokens?.['--ok']).toBe('#a7c8a5')
    expect(tokens?.['--warn']).toBe('#c8cd94')
    expect(tokens?.['--bad']).toBe('#d19c8d')
  })

  it('boosts low-contrast muted colors in light themes', () => {
    const tokens = tokensFromPalette(
      palette({
        mode: 'light',
        background: '#eff1f5',
        darker_background: '#d7d8dc',
        foreground: '#4c4f69',
        muted: '#acb0be',
        accent: '#1e66f5'
      })
    )
    expect(tokens).not.toBeNull()
    const muted = tokens?.['--muted'] ?? ''
    expect(contrastRatio(muted, '#eff1f5') ?? 0).toBeGreaterThanOrEqual(3)
    expect(contrastRatio(muted, '#d7d8dc') ?? 0).toBeGreaterThanOrEqual(3)
  })

  it('refuses unusable palettes', () => {
    expect(tokensFromPalette(null)).toBeNull()
    expect(tokensFromPalette(palette({ background: '#ffffff' }))).toBeNull()
    expect(
      tokensFromPalette(palette({ background: '#111111', foreground: '#222222' }))
    ).toBeNull()
  })

  it('applyThemeTokens is a safe no-op outside a DOM', () => {
    expect(() => applyThemeTokens(null)).not.toThrow()
  })
})
