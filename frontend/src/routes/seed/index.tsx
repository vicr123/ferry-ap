import { createFileRoute, Link } from '@tanstack/react-router'
import { gqlClient } from '#/graphql/client.ts'
import {
  UserSeedsDocument,
  type UserSeedsQuery,
} from '#/graphql/generated/graphql.ts'
import { useTranslation } from 'react-i18next'
import Styles from './index.module.css'
import { Heading } from '#/components/Heading.tsx'

export const Route = createFileRoute('/seed/')({
  component: RouteComponent,
  loader: async ({ context }) =>
    await context.queryClient.query({
      queryKey: ['user_seeds'],
      queryFn: async () => gqlClient.request(UserSeedsDocument),
    }),
})

function RouteComponent() {
  const data = Route.useLoaderData()
  const { t } = useTranslation()

  return (
    <div className={Styles.seeds}>
      <Heading title={t('SEEDS_TITLE')} />
      {t('SEEDS_DESCRIPTION')}
      {data.userSeeds.map((seed) => (
        <Seed key={seed.id} seed={seed} />
      ))}
    </div>
  )
}

function Seed({ seed }: { seed: UserSeedsQuery['userSeeds'][number] }) {
  return (
    <Link to={'/seed/$seed'} params={{ seed: seed.id }}>
      <div>{seed.id}</div>
    </Link>
  )
}
