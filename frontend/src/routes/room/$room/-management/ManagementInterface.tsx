import { ActionCardList } from '#/components/ActionCardList'
import { Section } from '#/components/Section'
import { useTranslation } from 'react-i18next'
import { ActionCard } from '#/components/ActionCard.tsx'
import { Button } from '#/components/Button.tsx'
import {
  useMutation,
  useQueryClient,
  useSuspenseQuery,
} from '@tanstack/react-query'
import { gqlClient } from '#/graphql/client.ts'
import {
  ChangeRoomPasswordDocument,
  type ChangeRoomPasswordMutationVariables,
  GetRoomDocument,
} from '#/graphql/generated/graphql.ts'
import {
  Dialog,
  DialogButtons,
  DialogContent,
  DialogTitle,
} from '#/components/Dialog.tsx'
import { useCallback, useEffect, useState } from 'react'
import { FormField } from '#/components/FormField.tsx'

export function ManagementInterface({
  room,
  token,
}: {
  room: string
  token: string
}) {
  const { t } = useTranslation()

  const [changePasswordDialogOpen, setChangePasswordDialogOpen] =
    useState(false)
  const [changeAdminPasswordDialogOpen, setChangeAdminPasswordDialogOpen] =
    useState(false)

  const getRoom = useSuspenseQuery({
    queryKey: ['room', room],
    queryFn: async () =>
      gqlClient.request(GetRoomDocument, {
        room: room,
      }),
  })

  if (getRoom.isPending) {
    return 'Please wait...'
  }

  if (getRoom.isError) {
    return 'Error'
  }

  return (
    <>
      <Section>{t('ROOM_ADMIN_WELCOME')}</Section>
      <Section>
        <ActionCardList title={t('ROOM_ADMIN_ROOM_SETTINGS')}>
          <ActionCard
            title={t('ROOM_ADMIN_PASSWORD')}
            subtitle={
              getRoom.data.room.hasPassword
                ? t('ROOM_ADMIN_PASSWORD_SET')
                : t('ROOM_ADMIN_PASSWORD_NOT_SET')
            }
          >
            <Button onClick={() => setChangePasswordDialogOpen(true)}>
              {t('ROOM_ADMIN_CHANGE')}
            </Button>
          </ActionCard>
          <ActionCard
            title={t('ROOM_ADMIN_ADMIN_PASSWORD')}
            subtitle={
              getRoom.data.room.hasAdminPassword
                ? t('ROOM_ADMIN_ADMIN_PASSWORD_SET')
                : t('ROOM_ADMIN_ADMIN_PASSWORD_NOT_SET')
            }
          >
            <Button onClick={() => setChangeAdminPasswordDialogOpen(true)}>
              {t('ROOM_ADMIN_CHANGE')}
            </Button>
          </ActionCard>
        </ActionCardList>
      </Section>

      <ChangePasswordDialog
        open={changePasswordDialogOpen}
        setOpen={setChangePasswordDialogOpen}
        roomId={room}
        modificationToken={token}
      />
      <ChangeAdminPasswordDialog
        open={changeAdminPasswordDialogOpen}
        setOpen={setChangeAdminPasswordDialogOpen}
        roomId={room}
        modificationToken={token}
      />
    </>
  )
}

function ChangePasswordDialog({
  open,
  setOpen,
  roomId,
  modificationToken,
}: {
  open: boolean
  setOpen: (open: boolean) => void
  roomId: string
  modificationToken: string
}) {
  const [password, setPassword] = useState('')
  const { t } = useTranslation()

  const queryClient = useQueryClient()
  const changeRoomPassword = useMutation({
    mutationFn: async (vars: ChangeRoomPasswordMutationVariables) => {
      return await gqlClient.request(ChangeRoomPasswordDocument, vars)
    },
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ['room', roomId] })
    },
  })

  const doPasswordChange = useCallback(async () => {
    await changeRoomPassword.mutateAsync({
      roomId,
      modificationToken,
      passwordType: 'PASSWORD',
      password: password || undefined,
    })

    setOpen(false)
  }, [password])

  useEffect(() => {
    if (open) {
      setPassword('')
    }
  }, [open])

  return (
    <Dialog open={open} setOpen={setOpen}>
      <DialogTitle>{t('ROOM_ADMIN_PASSWORD_CHANGE')}</DialogTitle>
      <DialogContent>
        <span>{t('ROOM_ADMIN_PASSWORD_DESCRIPTION')}</span>
        <FormField label={t('ROOM_ADMIN_PASSWORD_NEW_PASSWORD')}>
          <input
            type="password"
            value={password}
            onChange={(e) => setPassword(e.target.value)}
          />
        </FormField>
      </DialogContent>
      <DialogButtons>
        <Button onClick={() => setOpen(false)}>{t('DIALOG_CLOSE')}</Button>
        <Button onClick={doPasswordChange}>
          {t('ROOM_ADMIN_PASSWORD_CHANGE')}
        </Button>
      </DialogButtons>
    </Dialog>
  )
}

function ChangeAdminPasswordDialog({
  open,
  setOpen,
  roomId,
  modificationToken,
}: {
  open: boolean
  setOpen: (open: boolean) => void
  roomId: string
  modificationToken: string
}) {
  const [password, setPassword] = useState('')
  const { t } = useTranslation()

  const queryClient = useQueryClient()
  const changeRoomPassword = useMutation({
    mutationFn: async (vars: ChangeRoomPasswordMutationVariables) => {
      return await gqlClient.request(ChangeRoomPasswordDocument, vars)
    },
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ['room', roomId] })
    },
  })

  const doPasswordChange = useCallback(async () => {
    await changeRoomPassword.mutateAsync({
      roomId,
      modificationToken,
      passwordType: 'ADMIN_PASSWORD',
      password: password || undefined,
    })

    setOpen(false)
  }, [password])

  useEffect(() => {
    if (open) {
      setPassword('')
    }
  }, [open])

  return (
    <Dialog open={open} setOpen={setOpen}>
      <DialogTitle>{t('ROOM_ADMIN_ADMIN_PASSWORD_CHANGE')}</DialogTitle>
      <DialogContent>
        <span>{t('ROOM_ADMIN_ADMIN_PASSWORD_DESCRIPTION')}</span>
        <FormField label={t('ROOM_ADMIN_PASSWORD_NEW_PASSWORD')}>
          <input
            type="password"
            value={password}
            onChange={(e) => setPassword(e.target.value)}
          />
        </FormField>
      </DialogContent>
      <DialogButtons>
        <Button onClick={() => setOpen(false)}>{t('DIALOG_CLOSE')}</Button>
        <Button onClick={doPasswordChange}>
          {t('ROOM_ADMIN_ADMIN_PASSWORD_CHANGE')}
        </Button>
      </DialogButtons>
    </Dialog>
  )
}
