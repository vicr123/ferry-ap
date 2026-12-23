import { AwesomeGraphQLClient } from 'awesome-graphql-client'
import { print } from 'graphql/language/printer'
import type { TypedDocumentNode } from '@graphql-typed-document-node/core'

export const gqlClient = new AwesomeGraphQLClient({
  endpoint: '/api/graphql',
  formatQuery: (query: TypedDocumentNode) => print(query),
})
