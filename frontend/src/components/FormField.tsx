import type { ReactNode } from 'react'
import Styles from './FormField.module.css'

export function FormField({
  label,
  children,
}: {
  label: string
  children: ReactNode
}) {
  return (
    <div className={Styles.wrapper}>
      <span className={Styles.label}>{label}</span>
      <div className={Styles.children}>{children}</div>
    </div>
  )
}
