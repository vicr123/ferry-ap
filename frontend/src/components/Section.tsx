import type { ReactNode } from 'react'

import Styles from './Section.module.css'

export function Section({ children }: { children: ReactNode }) {
  return <div className={Styles.section}>{children}</div>
}
