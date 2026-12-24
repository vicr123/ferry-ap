import type { ReactNode } from 'react'
import Styles from './Button.module.css'
import { Link } from '@tanstack/react-router'

interface ButtonProps {
  children: ReactNode
  onClick: () => void
  link?: never
  disabled?: boolean
}

interface LinkButtonProps {
  children: ReactNode
  onClick?: never
  link: string
  disabled?: boolean
}

export function Button({
  children,
  link,
  onClick,
  disabled,
}: ButtonProps | LinkButtonProps) {
  if (link) {
    return (
      <Link className={Styles.button} to={link} disabled={disabled}>
        {children}
      </Link>
    )
  } else {
    return (
      <button className={Styles.button} onClick={onClick} disabled={disabled}>
        {children}
      </button>
    )
  }
}
