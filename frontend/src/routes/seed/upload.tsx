import { createFileRoute, useNavigate } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'

import Styles from './upload.module.css'
import { Icon } from '#/components/Icon.tsx'
import { Button } from '#/components/Button.tsx'
import { useRef, type DragEvent, useState } from 'react'
import { useMutation } from '@tanstack/react-query'
import { gqlClient } from '#/graphql/client.ts'
import { ImportSeedDocument } from '#/graphql/generated/graphql.ts'

export const Route = createFileRoute('/seed/upload')({
  component: RouteComponent,
})

function RouteComponent() {
  const filePickerRef = useRef<HTMLInputElement>(null)
  const navigate = useNavigate()
  const [dragging, setDragging] = useState(false)
  const { t } = useTranslation()

  const importSeed = useMutation({
    mutationFn: async (file: Blob) => {
      return await gqlClient.request(ImportSeedDocument, {
        seedFile: file,
      })
    },
  })

  const openFilePicker = () => {
    filePickerRef.current?.click()
  }

  const onFilePickerChange = () => {
    const files = filePickerRef.current?.files ?? []
    if (files.length > 0) {
      void performUpload(files[0])
    }
  }

  const performUpload = async (file: Blob) => {
    const response = await importSeed.mutateAsync(file)
    const newSeed = response.importSeed.seed
    void navigate({ to: '/seed/$seed', params: { seed: newSeed } })
  }

  const onDragEnter = (event: DragEvent<HTMLDivElement>) => {
    event.preventDefault()
    setDragging(true)
  }

  const onDragOver = (event: DragEvent<HTMLDivElement>) => {
    event.preventDefault()
    setDragging(true)
  }

  const onDragLeave = (event: DragEvent<HTMLDivElement>) => {
    event.preventDefault()
    setDragging(false)
  }

  const onDrop = (event: DragEvent<HTMLDivElement>) => {
    event.preventDefault()
    setDragging(false)
    const files = event.dataTransfer.files
    if (files.length > 0) {
      void performUpload(files[0])
    }
  }

  const classes = [Styles.upload]
  if (dragging) {
    classes.push(Styles.dragOver)
  }

  return (
    <div
      className={classes.join(' ')}
      onDragEnter={onDragEnter}
      onDragOver={onDragOver}
      onDragLeave={onDragLeave}
      onDrop={onDrop}
    >
      <div className={Styles.centered}>
        <Icon icon={'cloud-upload'} size={64} />
        <span>{t('UPLOAD_SEED')}</span>
        <span>{t('UPLOAD_SEED_DRAG_DROP')}</span>
        <Button disabled={importSeed.isPending} onClick={openFilePicker}>
          {t('UPLOAD_SEED_SELECT_FILE')}
        </Button>
        <input
          type={'file'}
          style={{ display: 'none' }}
          ref={filePickerRef}
          onChange={onFilePickerChange}
        />
      </div>
    </div>
  )
}
