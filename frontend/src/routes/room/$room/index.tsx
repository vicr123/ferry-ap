import { createFileRoute } from '@tanstack/react-router'
import { gqlClient } from '#/graphql/client.ts'
import {
  GetRoomDocument,
  type GetRoomQuery,
} from '#/graphql/generated/graphql.ts'
import { Heading } from '#/components/Heading.tsx'
import { Trans, useTranslation } from 'react-i18next'
import { Section } from '#/components/Section.tsx'

import { Button } from '#/components/Button.tsx'
import { ActionCard } from '#/components/ActionCard.tsx'
import { ActionCardList } from '#/components/ActionCardList.tsx'

export const Route = createFileRoute('/room/$room/')({
  component: RouteComponent,
  loader: async ({ context, params: { room } }) =>
    await context.queryClient.query({
      queryKey: ['room', room],
      queryFn: async () =>
        gqlClient.request(GetRoomDocument, {
          room: room,
        }),
    }),
})

function RouteComponent() {
  const roomInformation = Route.useLoaderData()
  const { room } = Route.useParams()
  const { t } = useTranslation()

  const canAdministrate =
    roomInformation.room.isCreator ||
    roomInformation.room.isAdmin ||
    roomInformation.room.hasAdminPassword

  return (
    <div>
      <Heading title={t('ROOM_TITLE', { room: room })} />
      <Section>
        <Trans
          i18nKey={'ROOM_INFORMATION'}
          values={{ code: roomInformation.room.connectionUrl }}
          components={{ code: <code /> }}
        />
      </Section>
      <Section>
        <ActionCardList title={t('ROOM_PLAYERS')}>
          {roomInformation.room.players.map((player) => (
            <Player
              player={player}
              key={player.name}
              connectionUrl={roomInformation.room.connectionUrl}
            />
          ))}
        </ActionCardList>
      </Section>
      <Section>
        <div>
          <Button
            link={{
              to: '/seed/$seed',
              params: { seed: roomInformation.room.seed },
            }}
          >
            {t('ROOM_PLAYER_GO_TO_SEED')}
          </Button>
          {canAdministrate && (
            <Button link={{ to: '/room/$room/admin', params: { room: room } }}>
              {t('ROOM_PLAYER_ADMINISTRATE')}
            </Button>
          )}
        </div>
      </Section>
    </div>
  )
}

function Player({
  player,
  connectionUrl,
}: {
  player: GetRoomQuery['room']['players'][number]
  connectionUrl: string
}) {
  const { t } = useTranslation()

  return (
    <ActionCard title={player.name} subtitle={player.game.name}>
      <Button
        onClick={() => {
          window.location.href = `archipelago://${player.name}:None@${connectionUrl}?game=${player.game.name}`
        }}
      >
        {t('ROOM_PLAYER_CONNECT')}
      </Button>
    </ActionCard>
  )
}
