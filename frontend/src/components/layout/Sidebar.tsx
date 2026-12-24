import Styles from './Sidebar.module.css'
import type { ReactNode } from 'react'
import { Link } from '@tanstack/react-router'

export function Sidebar() {
  return (
    <nav className={Styles.sidebar}>
      <div className={Styles.sidebarTop}>Sidebar</div>
      <SidebarItem slug="/">Home</SidebarItem>
      <SidebarItem slug={'/seed/upload'}>Upload New Seed</SidebarItem>
      <SidebarItem slug={'/seed'}>Seeds</SidebarItem>
    </nav>
  )
}

function SidebarItem({
  children,
  slug,
}: {
  children: ReactNode
  slug: string
}) {
  return (
    <Link
      to={slug}
      activeOptions={{ exact: true }}
      className={Styles.sidebarItem}
      activeProps={{ className: Styles.selected }}
    >
      {children}
    </Link>
  )
}
