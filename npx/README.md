# `@buntuu/cli` — lanceur npm

Télécharge le binaire natif correspondant à la plateforme depuis la release GitHub
`v<version>` (même version que ce paquet), **vérifie la somme SHA-256** publiée, puis exécute
le binaire avec les arguments reçus.

```sh
npx @buntuu/cli --version
npx @buntuu/cli serve --listen 0.0.0.0:8080

# ou installation globale : la commande s'appelle `buntu`
npm install -g @buntuu/cli
buntu --version
```

- Plateformes publiées : Linux x86-64/ARM64 (musl), macOS ARM64, Windows x86-64. Il n'y a pas
  de binaire macOS Intel.
- Cache : `~/.cache/buntu/<version>/` ; un binaire dont la somme ne correspond plus est
  retéléchargé.
- Aucun binaire n'est exécuté avant la vérification de l'empreinte.

## `serve()` : buNtu depuis Node, sans serveur à gérer

```js
const { serve } = require("@buntuu/cli"); // ou : import { serve } from "@buntuu/cli";
const OpenAI = require("openai");

const gateway = await serve({ config: "buntu.toml" });
const client = new OpenAI({ baseURL: `${gateway.baseUrl}/v1`, apiKey: "local" });
// … appels avec model: "chat" (alias de route)
await gateway.stop();
```

- `serve()` télécharge et vérifie le binaire (comme `npx`), le démarre sur un port libre avec
  une base temporaire (option `database` pour la garder), attend `/ready`, puis `stop()`
  l'arrête et nettoie. La passerelle est aussi arrêtée si le processus Node se termine.
- Options : `config`, `host`, `port`, `database`, `adminToken`, `timeout` (ms), `binary`.
- Même contrat que `buntuu.serve()` en Python ([ADR-0010](https://github.com/LordPhenixDeNetra/buNtu/blob/main/docs/adr/0010-no-ffi.md)).

## Client de l'API d'administration

Pour piloter buNtu sans la console : fournisseurs, clés, routes, journal des requêtes,
statistiques. Les chemins, paramètres, corps et réponses sont typés depuis `openapi.json` : un
chemin inconnu ou un champ obligatoire oublié est refusé à la compilation (TypeScript).

```js
import { admin, AdminError } from "@buntuu/cli/admin"; // ou require("@buntuu/cli/admin")

const client = admin({ baseUrl: "http://127.0.0.1:8080", token: process.env.BUNTU_ADMIN_TOKEN });

await client.request("POST", "/admin/v1/routes", {
  body: { alias: "chat", fallbacks: ["openai/gpt-4o-mini"] },
});
const provider = await client.request("GET", "/admin/v1/providers/{id}", { path: { id: "openai" } });

// Listes paginées : `list()` suit `next_cursor` et rend les éléments un par un.
for await (const entry of client.list("/admin/v1/requests", { query: { status: 500 } })) {
  console.log(entry.id, entry.model);
}

try {
  await client.request("DELETE", "/admin/v1/routes/{alias}", { path: { alias: "chat" } });
} catch (error) {
  if (error instanceof AdminError) console.error(error.status, error.code, error.message);
}
```

- `request(méthode, chemin, { path, query, body })` : une réponse 204 rend `undefined`.
- `AdminError` : `status`, `code` (code stable de buNtu), `type`, `message`, `source` (en-tête
  `x-buntu-error-source`).
- Avec `serve()` : `admin({ baseUrl: gateway.baseUrl, token })`, où `token` est l'option
  `adminToken` passée à `serve()`.
- Types des schémas : `import type { Schemas } from "@buntuu/cli/admin"`, puis
  `Schemas["RouteView"]`.
- Aucune dépendance à l'exécution : `fetch` natif (Node 18+).

## Remarques

- Paquet préfixé (`@buntuu/`) : npm refuse le nom `buntu` seul, jugé trop proche de `bun`.
