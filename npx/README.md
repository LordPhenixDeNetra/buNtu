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

## Remarques

- Paquet préfixé (`@buntuu/`) : npm refuse le nom `buntu` seul, jugé trop proche de `bun`.
