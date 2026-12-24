import Styles from './ActionCard.module.css'
import type { ReactNode } from 'react'

export function ActionCard({
  title,
  subtitle,
  children,
}: {
  title: ReactNode
  subtitle: ReactNode
  children: ReactNode
}) {
  return (
    <div className={Styles.card}>
      <span className={Styles.title}>{title}</span>
      <span className={Styles.subtitle}>{subtitle}</span>
      <div className={Styles.buttons}>{children}</div>
    </div>
  )
}
