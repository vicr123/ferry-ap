import Styles from './Icon.module.css'
import type { ComponentProps } from 'react'

const commitish = 'v1.10'

export function Icon({
  icon,
  flip,
  className,
  size,
  ...props
}: ComponentProps<'img'> & {
  icon: string
  flip?: boolean
  className?: string
  size?: number
}) {
  let content = `https://cdn.jsdelivr.net/gh/vicr123/contemporary-icons@${commitish}/actions/16/${icon}.svg`
  return (
    <img
      {...props}
      className={`${Styles.icon} ${flip && Styles.flipIcon} ${className}`}
      alt={icon}
      src={content}
      style={size ? { width: `${size}px`, height: `${size}px` } : undefined}
    />
  )
}
