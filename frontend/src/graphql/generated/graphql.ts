import type { TypedDocumentNode as DocumentNode } from '@graphql-typed-document-node/core';
export type Maybe<T> = T | null;
export type InputMaybe<T> = Maybe<T>;
/** All built-in and custom scalars, mapped to their actual values */
export type Scalars = {
  ID: { input: string; output: string; }
  String: { input: string; output: string; }
  Boolean: { input: boolean; output: boolean; }
  Int: { input: number; output: number; }
  Float: { input: number; output: number; }
  Upload: { input: Blob; output: Blob; }
};

export type Game = {
  __typename?: 'Game';
  datapackage: Scalars['String']['output'];
  name: Scalars['String']['output'];
};

export type ImportSeedResponse = {
  __typename?: 'ImportSeedResponse';
  seed: Scalars['String']['output'];
};

export type Player = {
  __typename?: 'Player';
  game: Game;
  name: Scalars['String']['output'];
};

export type Room = {
  __typename?: 'Room';
  games: Array<Game>;
  id: Scalars['String']['output'];
  players: Array<Player>;
};

export type Seed = {
  __typename?: 'Seed';
  games: Array<Game>;
  id: Scalars['String']['output'];
};

export type SpawnRoomResponse = {
  __typename?: 'SpawnRoomResponse';
  roomId: Scalars['String']['output'];
};

export type WebhostMutation = {
  __typename?: 'WebhostMutation';
  importSeed: ImportSeedResponse;
  spawnRoom: SpawnRoomResponse;
};


export type WebhostMutationImportSeedArgs = {
  seedFile: Scalars['Upload']['input'];
};


export type WebhostMutationSpawnRoomArgs = {
  seed: Scalars['String']['input'];
};

export type WebhostQuery = {
  __typename?: 'WebhostQuery';
  room: Room;
  seed: Seed;
  userSeeds: Array<Seed>;
};


export type WebhostQueryRoomArgs = {
  room: Scalars['String']['input'];
};


export type WebhostQuerySeedArgs = {
  seed: Scalars['String']['input'];
};

/** Internal type. DO NOT USE DIRECTLY. */
type Exact<T extends { [key: string]: unknown }> = { [K in keyof T]: T[K] };
/** Internal type. DO NOT USE DIRECTLY. */
export type Incremental<T> = T | { [P in keyof T]?: P extends ' $fragmentName' | '__typename' ? T[P] : never };
export type GetSeedQueryVariables = Exact<{
  seed: string;
}>;


export type GetSeedQuery = { seed: { id: string, games: Array<{ name: string }> } };

export type ImportSeedMutationVariables = Exact<{
  seedFile: Blob;
}>;


export type ImportSeedMutation = { importSeed: { seed: string } };

export type UserSeedsQueryVariables = Exact<{ [key: string]: never; }>;


export type UserSeedsQuery = { userSeeds: Array<{ id: string }> };


export const GetSeedDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"GetSeed"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"seed"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"String"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"seed"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"seed"},"value":{"kind":"Variable","name":{"kind":"Name","value":"seed"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}},{"kind":"Field","name":{"kind":"Name","value":"games"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"name"}}]}}]}}]}}]} as unknown as DocumentNode<GetSeedQuery, GetSeedQueryVariables>;
export const ImportSeedDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"mutation","name":{"kind":"Name","value":"ImportSeed"},"variableDefinitions":[{"kind":"VariableDefinition","variable":{"kind":"Variable","name":{"kind":"Name","value":"seedFile"}},"type":{"kind":"NonNullType","type":{"kind":"NamedType","name":{"kind":"Name","value":"Upload"}}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"importSeed"},"arguments":[{"kind":"Argument","name":{"kind":"Name","value":"seedFile"},"value":{"kind":"Variable","name":{"kind":"Name","value":"seedFile"}}}],"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"seed"}}]}}]}}]} as unknown as DocumentNode<ImportSeedMutation, ImportSeedMutationVariables>;
export const UserSeedsDocument = {"kind":"Document","definitions":[{"kind":"OperationDefinition","operation":"query","name":{"kind":"Name","value":"UserSeeds"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"userSeeds"},"selectionSet":{"kind":"SelectionSet","selections":[{"kind":"Field","name":{"kind":"Name","value":"id"}}]}}]}}]} as unknown as DocumentNode<UserSeedsQuery, UserSeedsQueryVariables>;