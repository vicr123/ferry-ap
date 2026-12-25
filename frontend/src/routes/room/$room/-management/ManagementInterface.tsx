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
  CheckLocationsDocument,
  type CheckLocationsMutationVariables,
  CollectReleaseLocationsDocument,
  type CollectReleaseLocationsMutationVariables,
  DisconnectPlayersDocument,
  type DisconnectPlayersMutationVariables,
  GetRoomDocument,
  type GetRoomQuery,
} from '#/graphql/generated/graphql.ts'
import {
  Dialog,
  DialogButtons,
  DialogContent,
  DialogTitle,
} from '#/components/Dialog.tsx'
import { useCallback, useEffect, useMemo, useState } from 'react'
import { FormField } from '#/components/FormField.tsx'
import type { DataPackage } from '#/datapackage.ts'
import Styles from './ManagementInterface.module.css'
import { CheckList } from '#/components/CheckList.tsx'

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
  const [disconnectPlayersDialogOpen, setDisconnectPlayersDialogOpen] =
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
          <ActionCard
            title={t('ROOM_ADMIN_DISCONNECT_PLAYERS')}
            subtitle={t('ROOM_ADMIN_DISCONNECT_PLAYERS_DESCRIPTION')}
          >
            <Button onClick={() => setDisconnectPlayersDialogOpen(true)}>
              {t('ROOM_ADMIN_DISCONNECT_PLAYERS')}
            </Button>
          </ActionCard>
        </ActionCardList>
      </Section>
      <Section>
        <ActionCardList title={t('ROOM_PLAYERS')}>
          {getRoom.data.room.players.map((player) => (
            <PlayerCard
              player={player}
              games={getRoom.data.room.games}
              roomId={room}
              modificationToken={token}
            />
          ))}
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
      <DisconnectPlayersDialog
        open={disconnectPlayersDialogOpen}
        setOpen={setDisconnectPlayersDialogOpen}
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
        <span>{t('ROOM_ADMIN_PASSWORD_DISCONNECT_NOTIFICATION')}</span>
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

function DisconnectPlayersDialog({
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
  const { t } = useTranslation()

  const disconnectPlayers = useMutation({
    mutationFn: async (vars: DisconnectPlayersMutationVariables) => {
      return await gqlClient.request(DisconnectPlayersDocument, vars)
    },
  })

  const doPasswordChange = useCallback(async () => {
    await disconnectPlayers.mutateAsync({
      roomId,
      modificationToken,
    })

    setOpen(false)
  }, [])

  return (
    <Dialog open={open} setOpen={setOpen}>
      <DialogTitle>{t('ROOM_ADMIN_DISCONNECT_PLAYERS')}</DialogTitle>
      <DialogContent>
        <span>{t('ROOM_ADMIN_DISCONNECT_PLAYERS_CONFIRM')}</span>
      </DialogContent>
      <DialogButtons>
        <Button onClick={() => setOpen(false)}>{t('DIALOG_CANCEL')}</Button>
        <Button onClick={doPasswordChange}>
          {t('ROOM_ADMIN_DISCONNECT_PLAYERS')}
        </Button>
      </DialogButtons>
    </Dialog>
  )
}

function PlayerCard({
  player,
  games,
  roomId,
  modificationToken,
}: {
  player: GetRoomQuery['room']['players'][number]
  games: GetRoomQuery['room']['games']
  roomId: string
  modificationToken: string
}) {
  const { t } = useTranslation()

  const [sendLocationDialogOpen, setSendLocationDialogOpen] = useState(false)
  const [releaseCollectDialogOpen, setReleaseCollectDialogOpen] =
    useState(false)

  const datapackage: DataPackage | undefined = JSON.parse(
    games.find((game) => game.name === player.game.name)?.datapackage ??
      'undefined',
  )

  return (
    <>
      <ActionCard title={player.name} subtitle={player.game.name}>
        {datapackage ? (
          <>
            <Button onClick={() => setSendLocationDialogOpen(true)}>
              {t('ROOM_ADMIN_SEND_LOCATION')}
            </Button>
            <Button onClick={() => setReleaseCollectDialogOpen(true)}>
              {t('ROOM_ADMIN_RELEASE_COLLECT')}
            </Button>
            <Button onClick={() => void 0}>{t('ROOM_ADMIN_SEND_ITEM')}</Button>
          </>
        ) : (
          t('ROOM_ADMIN_DATAPACKAGE_NOT_FOUND')
        )}
      </ActionCard>
      {datapackage && (
        <>
          <SendLocationDialog
            open={sendLocationDialogOpen}
            setOpen={setSendLocationDialogOpen}
            roomId={roomId}
            modificationToken={modificationToken}
            player={player}
            datapackage={datapackage}
          />
          <ReleaseCollectDialog
            open={releaseCollectDialogOpen}
            setOpen={setReleaseCollectDialogOpen}
            roomId={roomId}
            modificationToken={modificationToken}
            player={player}
          />
        </>
      )}
    </>
  )
}

function SendLocationDialog({
  open,
  setOpen,
  roomId,
  modificationToken,
  player,
  datapackage,
}: {
  open: boolean
  setOpen: (open: boolean) => void
  roomId: string
  modificationToken: string
  player: GetRoomQuery['room']['players'][number]
  datapackage: DataPackage
}) {
  const [selectedToSend, setSelectedToSend] = useState<number[]>([])
  const { t } = useTranslation()

  const queryClient = useQueryClient()
  const checkLocations = useMutation({
    mutationFn: async (vars: CheckLocationsMutationVariables) => {
      return await gqlClient.request(CheckLocationsDocument, vars)
    },
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ['room', roomId] })
    },
  })

  const doCheckLocations = useCallback(async () => {
    await checkLocations.mutateAsync({
      roomId,
      modificationToken,
      player: player.number,
      locations: selectedToSend,
    })
    setOpen(false)
  }, [selectedToSend])

  useEffect(() => {
    if (open) {
      setSelectedToSend([])
    }
  }, [open])

  const allLocations = useMemo(() => {
    const ids = [...player.checkedLocations, ...player.missingLocations]
    return Object.entries(datapackage.location_name_to_id).filter(([_, id]) =>
      ids.includes(id),
    )
  }, [player, datapackage])

  return (
    <Dialog open={open} setOpen={setOpen}>
      <DialogTitle>
        {t('ROOM_ADMIN_SEND_LOCATION_TITLE', { player: player.name })}
      </DialogTitle>
      <DialogContent>
        <span>
          {t('ROOM_ADMIN_SEND_LOCATIONS_DESCRIPTION', { player: player.name })}
        </span>
        <FormField label={t('ROOM_ADMIN_SEND_LOCATIONS_FIELD')}>
          <CheckList
            items={allLocations.map(([name, id]) => ({
              id,
              text: name,
              disabled: player.checkedLocations.includes(id),
            }))}
            selectedItems={selectedToSend}
            setSelectedItems={setSelectedToSend}
          />
        </FormField>
      </DialogContent>
      <DialogButtons>
        <Button onClick={() => setOpen(false)}>{t('DIALOG_CLOSE')}</Button>
        <Button onClick={doCheckLocations}>
          {t('ROOM_ADMIN_SEND_LOCATIONS')}
        </Button>
      </DialogButtons>
    </Dialog>
  )
}

function ReleaseCollectDialog({
  open,
  setOpen,
  roomId,
  modificationToken,
  player,
}: {
  open: boolean
  setOpen: (open: boolean) => void
  roomId: string
  modificationToken: string
  player: GetRoomQuery['room']['players'][number]
}) {
  const { t } = useTranslation()

  const queryClient = useQueryClient()
  const releaseCollect = useMutation({
    mutationFn: async (vars: CollectReleaseLocationsMutationVariables) => {
      return await gqlClient.request(CollectReleaseLocationsDocument, vars)
    },
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ['room', roomId] })
    },
  })

  const doRelease = useCallback(async () => {
    await releaseCollect.mutateAsync({
      roomId,
      modificationToken,
      operation: 'RELEASE',
      player: player.number,
    })

    setOpen(false)
  }, [])

  const doCollect = useCallback(async () => {
    await releaseCollect.mutateAsync({
      roomId,
      modificationToken,
      operation: 'COLLECT',
      player: player.number,
    })

    setOpen(false)
  }, [])

  return (
    <Dialog open={open} setOpen={setOpen}>
      <DialogTitle>{t('ROOM_ADMIN_RELEASE_COLLECT')}</DialogTitle>
      <DialogContent>
        <span>{t('ROOM_ADMIN_RELEASE_COLLECT_DESCRIPTION')}</span>
      </DialogContent>
      <DialogButtons>
        <Button onClick={() => setOpen(false)}>{t('DIALOG_CLOSE')}</Button>
        <Button onClick={doRelease}>
          {t('ROOM_ADMIN_RELEASE_COLLECT_RELEASE')}
        </Button>
        <Button onClick={doCollect}>
          {t('ROOM_ADMIN_RELEASE_COLLECT_COLLECT')}
        </Button>
      </DialogButtons>
    </Dialog>
  )
}
