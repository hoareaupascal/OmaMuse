import { useEffect, useRef } from 'react'

export interface ContextMenuItem {
  label: string
  onSelect: () => void
  danger?: boolean
  disabled?: boolean
}

interface ContextMenuProps {
  x: number
  y: number
  items: ContextMenuItem[]
  onClose: () => void
}

/** Small fixed-position menu used by gallery cards and explorer items. */
export function ContextMenu({ x, y, items, onClose }: ContextMenuProps) {
  const menuRef = useRef<HTMLDivElement>(null)

  useEffect(() => {
    const menu = menuRef.current
    menu?.querySelector<HTMLButtonElement>('.context-menu-item:not([disabled])')?.focus()

    const onPointerDown = (event: PointerEvent) => {
      if (!menuRef.current?.contains(event.target as Node)) onClose()
    }
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        event.stopPropagation()
        onClose()
        return
      }
      if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) return
      const buttons = Array.from(
        menuRef.current?.querySelectorAll<HTMLButtonElement>('.context-menu-item:not([disabled])') ??
          []
      )
      if (buttons.length === 0) return
      event.preventDefault()
      const activeIndex = buttons.indexOf(document.activeElement as HTMLButtonElement)
      let nextIndex = 0
      if (event.key === 'ArrowDown') nextIndex = (activeIndex + 1 + buttons.length) % buttons.length
      else if (event.key === 'ArrowUp') nextIndex = (activeIndex - 1 + buttons.length) % buttons.length
      else if (event.key === 'End') nextIndex = buttons.length - 1
      buttons[nextIndex]?.focus()
    }
    const onWindowBlur = () => onClose()
    document.addEventListener('pointerdown', onPointerDown, true)
    document.addEventListener('keydown', onKeyDown, true)
    window.addEventListener('blur', onWindowBlur)
    return () => {
      document.removeEventListener('pointerdown', onPointerDown, true)
      document.removeEventListener('keydown', onKeyDown, true)
      window.removeEventListener('blur', onWindowBlur)
    }
  }, [onClose])

  const estimatedHeight = items.length * 31 + 12
  const left = Math.max(8, Math.min(x, window.innerWidth - 190))
  const top = Math.max(8, Math.min(y, window.innerHeight - estimatedHeight - 8))

  return (
    <div
      ref={menuRef}
      className="context-menu"
      role="menu"
      style={{ left, top }}
      onContextMenu={event => event.preventDefault()}
    >
      {items.map((item, index) => (
        <button
          key={`${item.label}-${index}`}
          type="button"
          role="menuitem"
          className="context-menu-item"
          data-danger={item.danger || undefined}
          disabled={item.disabled}
          onClick={() => {
            onClose()
            item.onSelect()
          }}
        >
          {item.label}
        </button>
      ))}
    </div>
  )
}
