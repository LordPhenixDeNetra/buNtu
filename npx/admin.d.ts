// Types du client d'administration (`admin.js`). Les chemins, paramètres, corps et réponses
// viennent de `admin-schema.d.ts`, généré depuis `openapi.json` : rien n'est écrit à la main ici.
import type { components, paths } from "./admin-schema";

/** Schémas de l'API (`Schemas["RouteView"]`, `Schemas["CreateProvider"]`…). */
export type Schemas = components["schemas"];

export type Method = "GET" | "POST" | "PATCH" | "DELETE";

/** Chemins qui acceptent la méthode `M`. */
export type PathsFor<M extends Method> = {
  [P in keyof paths]: paths[P][Lowercase<M>] extends undefined ? never : P;
}[keyof paths];

type Operation<P extends keyof paths, M extends Method> =
  paths[P] extends Record<Lowercase<M>, infer O> ? NonNullable<O> : never;

type JsonBody<O> = O extends { requestBody: { content: { "application/json": infer B } } } ? B : never;

type Success<O> = O extends { responses: infer R }
  ? {
      [S in keyof R]: S extends 200 | 201
        ? R[S] extends { content: { "application/json": infer T } }
          ? T
          : never
        : never;
    }[keyof R]
  : never;

/** Réponse d'un appel réussi ; `undefined` pour un 204. */
export type Result<O> = [Success<O>] extends [never] ? undefined : Success<O>;

export type Options<O> = (O extends { parameters: { path: infer X } } ? { path: X } : { path?: undefined }) &
  (O extends { parameters: { query?: infer Q } } ? { query?: Q } : {}) &
  ([JsonBody<O>] extends [never] ? { body?: undefined } : { body: JsonBody<O> });

type Args<O> = {} extends Options<O> ? [options?: Options<O>] : [options: Options<O>];

/** Listes paginées par curseur (`data` + `next_cursor`). */
export type PagedPath = {
  [P in PathsFor<"GET">]: Result<Operation<P, "GET">> extends { data: unknown[]; next_cursor?: unknown } ? P : never;
}[PathsFor<"GET">];

type Item<P extends PagedPath> = Result<Operation<P, "GET">> extends { data: (infer I)[] } ? I : never;

export interface AdminClient {
  request<M extends Method, P extends PathsFor<M>>(
    method: M,
    path: P,
    ...args: Args<Operation<P, M>>
  ): Promise<Result<Operation<P, M>>>;
  list<P extends PagedPath>(path: P, ...args: Args<Operation<P, "GET">>): AsyncGenerator<Item<P>, void, undefined>;
}

export interface AdminOptions {
  /** URL de buNtu, ex. `http://127.0.0.1:8080` ou `gateway.baseUrl` de `serve()`. */
  baseUrl: string;
  /** Jeton d'administration (`BUNTU_ADMIN_TOKEN` ou celui affiché au premier démarrage). */
  token?: string;
  fetch?: typeof fetch;
}

export declare function admin(options: AdminOptions): AdminClient;

/** Erreur de l'API : `code` est le code stable de buNtu (`not_found`, `invalid_request`…). */
export declare class AdminError extends Error {
  readonly status: number;
  readonly code: string;
  readonly type: string;
  /** En-tête `x-buntu-error-source` (`client`, `gateway`, `provider`) s'il est présent. */
  readonly source: string | null;
}
