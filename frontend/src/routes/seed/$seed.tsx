import { createFileRoute } from '@tanstack/react-router'
import { gqlClient } from '#/graphql/client.ts'
import { GetSeedDocument } from '#/graphql/generated/graphql.ts'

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
  return <div>Response: {JSON.stringify(seedInformation, null, 4)}</div>
}
