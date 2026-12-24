import Styles from './Heading.module.css'
import { Button } from '#/components/Button.tsx'
import { Icon } from '#/components/Icon.tsx'

export function Heading({
  title,
  backLink,
}: {
  title: string
  backLink?: string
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
