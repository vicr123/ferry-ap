import { createFileRoute } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import { Heading } from '#/components/Heading.tsx'
import {
  type ComponentProps,
  type Dispatch,
  type SetStateAction,
  useEffect,
  useState,
} from 'react'
import { useQuery } from '@tanstack/react-query'
import { gqlClient } from '#/graphql/client.ts'
import { GetRoomAdministrationTokenDocument } from '#/graphql/generated/graphql.ts'
import { Section } from '#/components/Section.tsx'

export const Route = createFileRoute('/room/$room/admin')({
  component: RouteComponent,
})

function RouteComponent() {
  const { room } = Route.useParams()
  const { t } = useTranslation()

  const [administrationPassword, setAdministrationPassword] = useState<string>()

  const getAdministrationToken = useQuery({
    queryKey: ['room_administration_token', room],
    queryFn: async () => {
      return await gqlClient.request(GetRoomAdministrationTokenDocument, {
        room: room,
        adminPassword: administrationPassword,
      })
    },
    retry: false,
    enabled: false,
  })

  useEffect(() => {
    void getAdministrationToken.refetch()
  }, [])

  return (
    <div>
      <Heading
        title={t('ROOM_ADMIN_TITLE', { room })}
        backLink={{ to: '/room/$room', params: { room: room } }}
      />
      {getAdministrationToken.isPending && <Section>Loading...</Section>}
      {getAdministrationToken.error && (
        <ManageError
          setAdministrationPassword={setAdministrationPassword}
          administrationPassword={administrationPassword}
          onRetry={() => void getAdministrationToken.refetch()}
          error={
            getAdministrationToken.error as unknown as ComponentProps<
              typeof ManageError
            >['error']
          }
        />
      )}
      {getAdministrationToken.data && (
        <ManagementInterface
          token={getAdministrationToken.data.roomAdministrationToken}
        />
      )}
    </div>
  )
}

function ManageError({
  setAdministrationPassword,
  administrationPassword,
  onRetry,
  error,
}: {
  setAdministrationPassword: Dispatch<SetStateAction<string | undefined>>
  administrationPassword: string | undefined
  onRetry: () => void
  error: {
    extensions: {
      code:
        'UNAUTHORIZED' | 'ADMIN_PASSWORD_REQUIRED' | 'ADMIN_PASSWORD_INCORRECT'
    }
  }
}) {
  const { t } = useTranslation()

  if (
    error.extensions.code == 'ADMIN_PASSWORD_REQUIRED' ||
    error.extensions.code == 'ADMIN_PASSWORD_INCORRECT'
  ) {
    return <Section>Administration password etc.</Section>
  } else {
    return <Section>{t('ROOM_ADMIN_UNAUTHORIZED')}</Section>
  }
}

function ManagementInterface({ token }: { token: string }) {
  return <Section>Welcome to the management interface</Section>
}
