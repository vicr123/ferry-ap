import { createFileRoute, useNavigate } from '@tanstack/react-router'
import { gqlClient } from '#/graphql/client.ts'
import {
  GetSeedDocument,
  SpawnRoomDocument,
} from '#/graphql/generated/graphql.ts'
import { Heading } from '#/components/Heading.tsx'
import { Button } from '#/components/Button.tsx'
import { useMutation } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'

export const Route = createFileRoute('/seed/$seed')({
  component: RouteComponent,
  loader: async ({ context, params: { seed } }) =>
    await context.queryClient.query({
      queryKey: ['seed', seed],
      queryFn: async () =>
        gqlClient.request(GetSeedDocument, {
          seed: seed,
        }),
    }),
})

function RouteComponent() {
  const seedInformation = Route.useLoaderData()
  const navigate = useNavigate()
  const { seed } = Route.useParams()
  const { t } = useTranslation()

  const spawnRoom = useMutation({
    mutationFn: async (seed: string) => {
      return await gqlClient.request(SpawnRoomDocument, {
        seed: seed,
      })
    },
  })

  const onSpawnRoom = async () => {
    const spawnedRoom = await spawnRoom.mutateAsync(seed)
    navigate({
      to: '/room/$room',
      params: { room: spawnedRoom.spawnRoom.roomId },
    })
  }

  return (
    <div>
      <Heading
        title={t('SEED_TITLE', { seed: seed })}
        backLink={{ to: '/seed' }}
      />
      Response: {JSON.stringify(seedInformation, null, 4)}
      <Button onClick={onSpawnRoom}>Spawn Room</Button>
    </div>
  )
}
