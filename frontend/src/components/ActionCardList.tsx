import type { ReactNode } from 'react'
import Styles from './ActionCardList.module.css'

export function ActionCardList({
  title,
  children,
}: {
  title: ReactNode
  children: ReactNode
}) {
  return (
    <div className={Styles.list}>
      <span className={Styles.title}>{title}</span>
      <div className={Styles.cards}>{children}</div>
    </div>
  )
}
