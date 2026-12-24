import Styles from './Dialog.module.css'
import type { ReactNode } from 'react'

export function Dialog({
  open,
  setOpen,
  children,
}: {
  open: boolean
  setOpen: (open: boolean) => void
  children: ReactNode
}) {
  if (!open) {
    return null
  }

  return (
    <div className={Styles.scrim} onClick={() => setOpen(false)}>
      <div
        className={Styles.dialog}
        onClick={(e) => {
          e.stopPropagation()
        }}
      >
        {children}
      </div>
    </div>
  )
}

export function DialogTitle({ children }: { children: ReactNode }) {
  return <h2 className={Styles.title}>{children}</h2>
}

export function DialogContent({ children }: { children: ReactNode }) {
  return <div className={Styles.content}>{children}</div>
}

export function DialogButtons({ children }: { children: ReactNode }) {
  return <div className={Styles.buttons}>{children}</div>
}
