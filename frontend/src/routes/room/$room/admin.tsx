import { createFileRoute } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import { Heading } from '#/components/Heading.tsx'
import {
  type ComponentProps,
  type Dispatch,
  type SetStateAction,
  Suspense,
  useEffect,
  useState,
} from 'react'
import { useQuery } from '@tanstack/react-query'
import { gqlClient } from '#/graphql/client.ts'
import { GetRoomAdministrationTokenDocument } from '#/graphql/generated/graphql.ts'
import { Section } from '#/components/Section.tsx'
import { ManagementInterface } from '#/routes/room/$room/-management/ManagementInterface.tsx'
import Styles from './admin.module.css'
import { FormField } from '#/components/FormField.tsx'
import { Button } from '#/components/Button.tsx'

export const Route = createFileRoute('/room/$room/admin')({
  component: RouteComponent,
})

function RouteComponent() {
  const { room } = Route.useParams()
  const { t } = useTranslation()

  return (
    <Suspense
      fallback={
        <div>
          <Heading
            title={t('ROOM_ADMIN_TITLE', { room })}
            backLink={{ to: '/room/$room', params: { room: room } }}
          />
        </div>
      }
    >
      <AdminInterfacePage />
    </Suspense>
  )
}

function AdminInterfacePage() {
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
      {getAdministrationToken.isPending ? (
        <Section>Loading...</Section>
      ) : getAdministrationToken.error ? (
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
      ) : (
        <ManagementInterface
          room={room}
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
    return (
      <Section>
        <div className={Styles.spacer}>
          <span>{t('ROOM_ADMIN_PASSWORD_REQUIRED')}</span>
          <FormField label={t('ROOM_ADMIN_ADMIN_PASSWORD')}>
            <input
              type={'password'}
              value={administrationPassword}
              onChange={(e) => setAdministrationPassword(e.target.value)}
            />
          </FormField>
          <Button onClick={onRetry}>{t('ROOM_ADMIN_LOGIN')}</Button>
        </div>
      </Section>
    )
  } else {
    return <Section>{t('ROOM_ADMIN_UNAUTHORIZED')}</Section>
  }
}
