import type { ReactNode } from 'react'
import Styles from './Button.module.css'
import {
  Link,
  type RegisteredRouter,
  type ValidateLinkOptions,
} from '@tanstack/react-router'

interface ButtonProps {
  children: ReactNode
  onClick: () => void
  link?: never
  disabled?: boolean
}

interface LinkButtonProps<TRouter extends RegisteredRouter, TOptions> {
  children: ReactNode
  onClick?: never
  link: ValidateLinkOptions<TRouter, TOptions>
  disabled?: boolean
}

export function Button<
  TRouter extends RegisteredRouter = RegisteredRouter,
  TOptions = unknown,
>({
  children,
  link,
  onClick,
  disabled,
}: ButtonProps | LinkButtonProps<TRouter, TOptions>) {
  if (link) {
    return (
      // @ts-expect-error
      <Link {...link} className={Styles.button} disabled={disabled}>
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
