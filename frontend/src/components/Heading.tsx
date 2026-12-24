import Styles from './Heading.module.css'
import { Button } from '#/components/Button.tsx'
import { Icon } from '#/components/Icon.tsx'
import type {
  RegisteredRouter,
  ValidateLinkOptions,
} from '@tanstack/react-router'

export function Heading<
  TRouter extends RegisteredRouter = RegisteredRouter,
  TOptions = unknown,
>({
  title,
  backLink,
}: {
  title: string
  backLink?: ValidateLinkOptions<TRouter, TOptions>
}) {
  return (
    <div className={Styles.heading}>
      {backLink && (
        <Button link={backLink}>
          <div className={Styles.buttonContent}>
            <Icon icon={'go-previous'} />
          </div>
        </Button>
      )}
      <h1 className={Styles.h1}>{title}</h1>
    </div>
  )
}
