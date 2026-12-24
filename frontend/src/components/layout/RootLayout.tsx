import type { ReactNode } from 'react'
import Styles from './RootLayout.module.css'
import { Sidebar } from '#/components/layout/Sidebar.tsx'

export function RootLayout({ children }: { children: ReactNode }) {
  return (
    <div className={Styles.layout}>
      <Sidebar />
      <div className={Styles.content}>{children}</div>
    </div>
  )
}
