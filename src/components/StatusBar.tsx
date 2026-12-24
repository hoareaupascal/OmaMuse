interface StatusBarProps {
  context: string
  theme: string | null
  mode: string
  followingOmarchy: boolean
}

export function StatusBar({ context, theme, mode, followingOmarchy }: StatusBarProps) {
  return (
    <footer className="statusbar">
      <div className="statusbar-left">
        <span>Local library</span>
        <span className="statusbar-divider" aria-hidden />
        <span>{context}</span>
      </div>
      <div className="statusbar-right">
        <span>{theme ?? 'Tokyo Night'}</span>
        <span className="statusbar-divider" aria-hidden />
        <span>{followingOmarchy ? mode : 'fallback'}</span>
      </div>
    </footer>
  )
}
