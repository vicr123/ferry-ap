import Styles from './Sidebar.module.css'
import  { type ReactNode } from 'react'
import { Link } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'

export function Sidebar() {
  const {t} = useTranslation();

  return (
    <nav className={Styles.sidebar}>
      <div className={Styles.sidebarTop}>Ferry</div>
      <SidebarItem slug="/">{t("SIDEBAR_HOME")}</SidebarItem>
      <SidebarItem slug={'/seed/upload'}>{t("SIDEBAR_UPLOAD_NEW_SEED")}</SidebarItem>
      <SidebarItem slug={'/seed'}>{t("SIDEBAR_SEEDS")}</SidebarItem>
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
