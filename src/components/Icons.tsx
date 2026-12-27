import type { SVGProps } from 'react'

type IconProps = SVGProps<SVGSVGElement>

const stroke = {
  width: 16,
  height: 16,
  viewBox: '0 0 24 24',
  fill: 'none',
  stroke: 'currentColor',
  strokeWidth: 1.6,
  strokeLinecap: 'round',
  strokeLinejoin: 'round'
} as const

export function SidebarIcon(props: IconProps) {
  return (
    <svg {...stroke} aria-hidden {...props}>
      <rect x="3" y="4" width="18" height="16" rx="1.5" />
      <path d="M9 4v16" />
    </svg>
  )
}

export function SearchIcon(props: IconProps) {
  return (
    <svg {...stroke} aria-hidden {...props}>
      <circle cx="11" cy="11" r="6.5" />
      <path d="m20 20-4-4" />
    </svg>
  )
}

/** Masonry-like frames — the library view. */
export function LibraryIcon(props: IconProps) {
  return (
    <svg {...stroke} aria-hidden {...props}>
      <rect x="3" y="3.5" width="7.5" height="8" rx="1" />
      <rect x="13.5" y="3.5" width="7.5" height="5" rx="1" />
      <rect x="3" y="14.5" width="7.5" height="6" rx="1" />
      <rect x="13.5" y="11.5" width="7.5" height="9" rx="1" />
    </svg>
  )
}

export function HeartIcon({ filled, ...props }: IconProps & { filled?: boolean }) {
  return (
    <svg {...stroke} aria-hidden fill={filled ? 'currentColor' : 'none'} {...props}>
      <path d="M12 20s-7-4.4-7-9.3A4 4 0 0 1 12 7.6a4 4 0 0 1 7 3.1C19 15.6 12 20 12 20Z" />
    </svg>
  )
}

export function SettingsIcon(props: IconProps) {
  return (
    <svg {...stroke} aria-hidden {...props}>
      <circle cx="12" cy="12" r="3.2" />
      <path d="M19.4 15a1.7 1.7 0 0 0 .3 1.9l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.9-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.9.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.9 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.9l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.9.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.9-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.9V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1Z" />
    </svg>
  )
}

export function CloseIcon(props: IconProps) {
  return (
    <svg {...stroke} aria-hidden {...props}>
      <path d="M6 6l12 12M18 6 6 18" />
    </svg>
  )
}

/** Arrow into a tray — import images. */
export function ImportIcon(props: IconProps) {
  return (
    <svg {...stroke} aria-hidden {...props}>
      <path d="M12 4v10" />
      <path d="m8 11 4 4 4-4" />
      <path d="M4 17v2.5A1.5 1.5 0 0 0 5.5 21h13a1.5 1.5 0 0 0 1.5-1.5V17" />
    </svg>
  )
}

/** Stacked frames — a collection. */
export function CollectionIcon(props: IconProps) {
  return (
    <svg {...stroke} aria-hidden {...props}>
      <path d="M12 3.5 3.5 8l8.5 4.5L20.5 8 12 3.5Z" />
      <path d="m3.5 12.5 8.5 4.5 8.5-4.5" />
      <path d="m3.5 16.5 8.5 4.5 8.5-4.5" />
    </svg>
  )
}

export function FolderIcon(props: IconProps) {
  return (
    <svg {...stroke} aria-hidden {...props}>
      <path d="M3 6.5A1.5 1.5 0 0 1 4.5 5h4.2l2 2h8.8A1.5 1.5 0 0 1 21 8.5v9A1.5 1.5 0 0 1 19.5 19h-15A1.5 1.5 0 0 1 3 17.5v-11Z" />
    </svg>
  )
}

export function ChevronRightIcon(props: IconProps) {
  return (
    <svg {...stroke} aria-hidden {...props}>
      <path d="m9 6 6 6-6 6" />
    </svg>
  )
}

export function ChevronDownIcon(props: IconProps) {
  return (
    <svg {...stroke} aria-hidden {...props}>
      <path d="m6 9 6 6 6-6" />
    </svg>
  )
}

export function PlusIcon(props: IconProps) {
  return (
    <svg {...stroke} aria-hidden {...props}>
      <path d="M12 5v14M5 12h14" />
    </svg>
  )
}

export function MoreIcon(props: IconProps) {
  return (
    <svg {...stroke} aria-hidden {...props}>
      <circle cx="5" cy="12" r="1.2" fill="currentColor" stroke="none" />
      <circle cx="12" cy="12" r="1.2" fill="currentColor" stroke="none" />
      <circle cx="19" cy="12" r="1.2" fill="currentColor" stroke="none" />
    </svg>
  )
}

export function ChevronLeftIcon(props: IconProps) {
  return (
    <svg {...stroke} aria-hidden {...props}>
      <path d="m15 6-6 6 6 6" />
    </svg>
  )
}

export function CopyIcon(props: IconProps) {
  return (
    <svg {...stroke} aria-hidden {...props}>
      <rect x="9" y="9" width="11" height="11" rx="1.5" />
      <path d="M15 5.5A1.5 1.5 0 0 0 13.5 4H5.5A1.5 1.5 0 0 0 4 5.5v8A1.5 1.5 0 0 0 5.5 15" />
    </svg>
  )
}

export function CheckIcon(props: IconProps) {
  return (
    <svg {...stroke} aria-hidden {...props}>
      <path d="m5 12.5 4.5 4.5L19 7" />
    </svg>
  )
}

export function TagIcon(props: IconProps) {
  return (
    <svg {...stroke} aria-hidden {...props}>
      <path d="M20.6 13.4 11 3.8H4v7l9.6 9.6a2 2 0 0 0 2.8 0l4.2-4.2a2 2 0 0 0 0-2.8Z" />
      <circle cx="7.5" cy="7.5" r="1.2" fill="currentColor" stroke="none" />
    </svg>
  )
}

export function ImageIcon(props: IconProps) {
  return (
    <svg {...stroke} aria-hidden {...props}>
      <rect x="3" y="4" width="18" height="16" rx="1.5" />
      <circle cx="8.5" cy="9.5" r="1.5" />
      <path d="m21 15-5-5-8 8" />
    </svg>
  )
}

/** Stacked frames — a multi-image set. */
export function SetIcon(props: IconProps) {
  return (
    <svg {...stroke} aria-hidden {...props}>
      <rect x="7.5" y="7.5" width="12.5" height="11.5" rx="1.5" />
      <path d="M5 16.5V6.5A1.5 1.5 0 0 1 6.5 5h10.5" />
      <path d="m10.5 16 2.8-2.8 2 2 3-3" />
    </svg>
  )
}

export function AlertIcon(props: IconProps) {
  return (
    <svg {...stroke} aria-hidden {...props}>
      <path d="M12 4 2.8 20h18.4L12 4Z" />
      <path d="M12 10v4M12 17.2v.1" />
    </svg>
  )
}
