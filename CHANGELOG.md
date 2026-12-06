# Journal des modifications

Toutes les évolutions notables de buNtu sont consignées ici.

Le format suit [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) et le projet respecte
le [versionnage sémantique](https://semver.org/lang/fr/) (avant 1.0, une mineure peut casser :
voir `docs/release.md`).

## [0.6.0] - 2026-12-06

buNtu se pilote depuis le code : clients de l'API d'administration en TypeScript et en Python,
et génération d'un client pour tout autre langage depuis `openapi.json` (T4.4).

### À noter

- **Client d'administration TypeScript** : `import { admin } from "@buntuu/cli/admin"`.
  Chemins, paramètres, corps et réponses typés depuis `openapi.json` ; jeton d'administration,
  pagination par curseur (`list()`), erreurs `AdminError` avec le code stable de buNtu.
- **Client d'administration Python** : `from buntuu.admin import admin`, même interface,
  bibliothèque standard seulement.
- **Autres langages** : `openapi.json` est désormais accepté par openapi-generator (description
  de chaque réponse, authentification par jeton déclarée, opérations regroupées par ressource). Voir
  `docs/langages.md`, section « API d'administration depuis un autre langage ».
- **Changement de comportement** : un fournisseur, une route, une clé ou une entrée du journal
  inconnus dans l'API d'administration répondent maintenant **404 `not_found`**, comme
  `openapi.json` l'a toujours documenté, et non plus 400 `invalid_request`. Un script qui
  testait le 400 doit tester le 404 ou `error.code == "not_found"`.
- **Écart à la procédure** : la campagne de benchmark exigée avant une mineure
  (`docs/release.md`) n'a pas été refaite, comme pour la v0.5.0. Le chemin des requêtes n'a pas
  changé ; seules l'administration et sa spécification ont bougé.

### Nouveautés

- **npx** : Add a typed client for the admin API
- **schema** : Add a not_found gateway error
- **python** : Add a client for the admin API

### Corrections

- **gateway** : Answer 404 for unknown admin resources
- **gateway** : Make openapi.json usable by client generators

### Documentation

- Record release v0.5.0
- Document the TypeScript admin client and track T4.4
- Translate and document the not_found error
- Document the Python admin client and track T4.4
- Explain how to generate an admin client for any language
- Mark T4.4 as done

### Tests

- **npx** : Cover the admin client and check its types
- **python** : Cover the admin client

### Maintenance

- **sdk** : Run the admin client tests and check its generated types
- Regenerate the TypeScript types from openapi.json

### Contributeurs

- @LordPhenixDeNetra
- @NetraDevLPDN

## [0.5.0] - 2026-12-05

Jalon MVP (cahier §14) : toutes les tâches de la phase 1 sont livrées. buNtu parle désormais
les trois grands protocoles : OpenAI, Anthropic et Google GenAI.

### À noter

- **Point d'entrée natif Google GenAI** : `POST /genai/{v1,v1beta}/models/<modèle>:generateContent`
  et `:streamGenerateContent`. Les SDK officiels `google-genai` (Python) et `@google/genai`
  (TypeScript) fonctionnent en changeant seulement leur URL de base
  (`http://127.0.0.1:8080/genai`). Le modèle reste un alias de route ou une cible
  `fournisseur/modèle` : la requête peut partir vers n'importe quel fournisseur, et la réponse
  revient au format Gemini. Voir `docs/langages.md`.
- **SDK vérifiés à chaque PR** : OpenAI en Python, TypeScript, Go, Java et .NET ; Anthropic en
  Python et TypeScript ; Google GenAI en Python et TypeScript.
- **Écart à la procédure** : la campagne de benchmark exigée avant une mineure
  (`docs/release.md`) n'a pas été refaite, comme pour la v0.4.0. La passerelle gagne une
  route ; les chemins existants n'ont pas changé.

### Nouveautés

- **gateway** : Add the native Google GenAI endpoint

### Corrections

- **gateway** : Translate two error messages left in French

### Documentation

- Record release v0.4.0
- **sdk** : Mark Java and .NET as checked in CI
- Document the Google GenAI endpoint and track T3.19

### Tests

- **sdk** : Add Java proofs with the official OpenAI SDK
- **sdk** : Add .NET proofs with the official OpenAI SDK
- **sdk** : Fail the Java proofs when no test runs
- **gateway** : Cover the GenAI endpoint and its journalling
- **sdk** : Check the official Google GenAI SDKs against buNtu in CI

### Maintenance

- **sdk** : Run the Java and .NET SDK proofs

### Contributeurs

- @LordPhenixDeNetra
- @NetraDevLPDN

## [0.4.0] - 2026-11-30

buNtu depuis Node sans serveur à gérer, comme en Python depuis la v0.3.0.

### À noter

- **`serve()` pour Node** : `import { serve } from "@buntuu/cli"` démarre buNtu sur un port
  libre (binaire téléchargé et vérifié par SHA-256) et `stop()` l'arrête. Même contrat que
  `buntuu.serve()` en Python. La commande `npx @buntuu/cli` ne change pas.
- **SDK Anthropic TypeScript** vérifié à chaque PR, en plus du SDK Python.
- **Livraison** : le paquet Python peut être republié seul pour une release existante
  (`python_only`) ; nouvelle rubrique de dépannage dans `docs/release.md`.
- **Écart à la procédure** : la campagne de benchmark exigée avant une mineure
  (`docs/release.md`) n'a pas été faite, sur décision du mainteneur. Le code de la passerelle
  n'a pas changé depuis la v0.3.0.

### Nouveautés

- **npx** : Add serve() to start buNtu from Node

### Corrections

- **release** : Download every binary in the PyPI job and allow a Python-only run

### Documentation

- Record release v0.3.0
- **sdk** : Tick the first PyPI publication
- **sdk** : Mark the Anthropic TypeScript SDK as checked in CI
- **release** : Add a troubleshooting section
- **npx** : Document serve() for Node

### Tests

- **sdk** : Add Anthropic TypeScript SDK proofs

### Maintenance

- **sdk** : Run the Anthropic TypeScript proofs in the sdk job
- **sdk** : Run the Node serve() tests against the built binary

### Contributeurs

- @LordPhenixDeNetra
- @NetraDevLPDN

## [0.3.0] - 2026-11-30

buNtu depuis Python sans serveur à gérer, et compatibilité Go vérifiée en continu.

### À noter

- **Paquet Python `buntuu`** : `pip install buntuu` installe le binaire signé de la release ;
  `buntuu.serve()` le démarre sur un port libre et l'arrête à la sortie. Plateformes : Linux
  x86-64 et ARM64, macOS ARM64, Windows x86-64 (`docs/langages.md`).
- **SDK officiel OpenAI pour Go** vérifié à chaque PR, comme Python et TypeScript.
- **Décision** : pas de mode bibliothèque C/FFI ; buNtu reste un binaire séparé joint en HTTP
  (ADR-0010).
- **Écart à la procédure** : la campagne de benchmark exigée avant une mineure
  (`docs/release.md`) n'a pas été faite pour cette version, sur décision du mainteneur. Le
  code de la passerelle n'a pas changé depuis la v0.2.1.

### Nouveautés

- **python** : Add the buntuu package that embeds and starts the binary

### Corrections

- **sdk** : Never reuse cached Go test results

### Documentation

- Record release v0.2.1
- Call buNtu from any language and track the SDK roadmap
- **adr** : ADR-0010 no C/FFI library mode, a separate binary over HTTP
- **python** : Document the buntuu package and its PyPI prerequisite

### Tests

- **sdk** : Check the official OpenAI Go SDK against buNtu in CI

### Maintenance

- **sdk** : Run the buntuu package tests against the built binary
- **release** : Publish the buntuu wheels to PyPI

### Contributeurs

- @LordPhenixDeNetra
- @NetraDevLPDN

## [0.2.1] - 2026-11-26

Correctif de livraison de la v0.2.0 : même code, avec cette fois les archives et les
installateurs.

### Corrections

- **release** : la v0.2.0 est parue sans archives `.tar.xz`/`.zip` ni installateurs shell et
  PowerShell. Une ligne de ses notes ressemblait à un jeton d'authentification ; GitHub Actions
  l'a masquée et a supprimé la sortie du plan cargo-dist, ce qui a sauté la construction des
  archives. La ligne est reformulée, et `node scripts/release.mjs check vX.Y.Z` refuse
  désormais ce type de texte dans les notes d'une version.

### Contributeurs

- @LordPhenixDeNetra
- @NetraDevLPDN

## [0.2.0] - 2026-11-26

Console entièrement repensée, statistiques côté serveur, rotation de la clé maître, requêtes SQL
vérifiées à la compilation et mode réel du kit de conformité.

### À noter

- **Messages en anglais** : les messages d'erreur de l'API (`error.message`) et la sortie de la
  CLI sont désormais en anglais. Les `error.code`, statuts HTTP et types d'erreur ne changent
  pas : un client qui teste `error.code` n'est pas concerné.
- **Console** : nouveau design (polices Geist, thème sombre par défaut, le choix reste
  mémorisé), palette de commandes `Ctrl/⌘ + K`, langue du navigateur suivie par défaut.
- **API d'administration** : `GET /admin/v1/stats` (agrégats sur une fenêtre glissante) et
  `PATCH /admin/v1/providers/{id}/keys/{index}` (poids d'une clé) ; les routes inconnues sous
  `/v1`, `/admin` et `/anthropic` répondent par une 404 JSON (`not_found`).
- **CLI** : `buntu secrets rotate <fichier>` réchiffre toutes les clés avec une nouvelle clé
  maître.
- **Écart à la procédure** : la campagne de benchmark exigée avant une mineure
  (`docs/release.md`) n'a pas été faite pour cette version, sur décision du mainteneur.

### Nouveautés

- **ui** : Translate API errors from their stable code
- **store** : Check sqlx queries at compile time with an offline cache
- **cli** : Add buntu secrets rotate and flush the request log at shutdown
- **ui** : Follow the browser language and test FR/EN parity and mobile layout
- **gateway** : Edit key weights and expose request stats in the admin API
- **ui** : Add a command palette, editable key weights and server-side overview stats
- **ui** : New design system with Geist fonts and a dark default theme
- **ui** : Redesign the shell and every console screen

### Corrections

- **deps** : Bump sqlx to 0.9 and url to 2.5.9 for RustSec advisories
- **gateway** : Return API error messages in English
- **gateway** : Keep the log writer and answer JSON 404 under API prefixes
- **gateway** : Wipe the temporary authorization header value and drop a request clone
- **cli** : Print CLI and process messages in English
- **ci** : Make the workflow file valid YAML again

### Documentation

- Rank the review checklist by priority
- Lift resolved reserves and record releases v0.1.0 to v0.1.3
- **adr** : T0.1 keep the name buNtu and ask Canonical for its opinion
- **adr** : T0.1 record the trademark enquiry sent to Canonical
- **adr** : T0.1 record the USPTO trademark search
- Tick the owner-side npm actions in the review
- Record the P2 review items done on 2026-11-25
- Tick the P3 items of the 2026-11-05 review
- **design** : Record the redesigned console design system

### Tests

- **conformance** : Add the live mode of the conformance kit

### Maintenance

- **core** : Apply cargo fmt to the fallback test

### Contributeurs

- @LordPhenixDeNetra
- @NetraDevLPDN

## [0.1.3] - 2026-11-09

### Corrections

- **npm** : Declare the repository required by npm provenance

## [0.1.2] - 2026-11-09

### Corrections

- **npm** : Read the launcher version from its own package.json

### Maintenance

- **npm** : Publish the launcher under the buntuu npm organisation
- **release** : Publish the npm launcher with npm trusted publishing

## [0.1.1] - 2026-11-09

### Corrections

- **release** : Publish semver image tags and the macOS launcher binary

### Maintenance

- **npm** : Publish the launcher as @buntu/cli

## [0.1.0] - 2026-11-08

Première **alpha publique** (cahier §14) : une passerelle IA auto-hébergée, en un seul binaire,
qui expose une API compatible OpenAI devant plusieurs fournisseurs.

**Points forts**

- Fournisseurs : OpenAI, Anthropic, Gemini, et tout service compatible OpenAI (préréglages vLLM,
  Groq, OpenRouter, Ollama).
- API : `/v1/chat/completions` (JSON et flux SSE), `/v1/embeddings`, `/v1/models`, et l'endpoint
  natif Anthropic `/anthropic/v1/messages`.
- Fiabilité : alias de modèles et chaînes de repli, réessais avec budget global, quatre
  timeouts, sélection pondérée des clés avec pause sur 429, TLS amont.
- Administration : API REST v1 protégée par jeton, console web FR/EN (thèmes clair et sombre),
  configuration en trois couches (base < fichier < environnement), secrets chiffrés au repos.
- Exploitation : journal des requêtes, métriques Prometheus, `buntu health`, image distroless
  non root avec volume `/data`.
- Livraison : binaires Linux (x86-64, ARM64), macOS ARM64 et Windows, image multi-arch, lanceur
  `npx buntu`, sommes signées et SBOM.

**Limites connues**

- Alpha : avant 1.0, une version mineure peut casser l'API ou la configuration.
- Le nom du projet est en cours de validation (T0.1, ADR-0001) et pourrait changer.
- Les crates ne sont pas publiées sur crates.io.
- Les messages d'erreur de l'API mélangent anglais et français (revue §5).
- La vue d'ensemble de la console calcule le trafic sur les 100 dernières requêtes du journal.

### Nouveautés

- **gateway** : Require a bearer token on the admin API
- **store** : Persist the configuration base layer
- **core** : Merge base, file and environment configuration layers
- **gateway** : Persist admin changes in the base configuration layer
- **ui** : Add the console design system and shared CSS tokens
- **ui** : Redesign the console on the design system
- **cli** : Add buntu health and a container HEALTHCHECK

### Corrections

- **store** : Write request log batches in one transaction
- **gateway** : Harden the upstream request path

### Sécurité

- **security** : Create the master key file on first start

### Refonte interne

- **providers** : Move the auth header into the Provider trait
- **gateway** : Share the request path and journal every route

### Documentation

- Add repository review checklist
- Tick review section 1 as done
- Move the specification and agent guide into docs/
- Refresh stale status and descriptions
- Record the configuration source decision (ADR-0008)
- **adr** : Propose ADR-0001 for the project name
- **adr** : Record preliminary trademark findings for the name

### Maintenance

- **release** : Trigger the delivery workflow after the Release workflow
- **release** : Fix cosign image casing, smoke repo context and npm version
- **release** : Download checksums before signing them and filter workflow_run
- **release** : Tag the container image with the release tag
- Remove empty placeholder crates and tidy manifests
- Fix .gitignore encoding and enforce LF line endings
- **ui** : Add @lucide/svelte for SVG icons
- **docker** : Move the image to deploy/ and harden it
- **release** : Add version management and the release procedure

## [0.0.1-rc.1] - 2026-11-04

### Nouveautés

- **mock** : Add deterministic provider endpoints and control headers
- **schema** : Add the canonical v0 types
- **gateway** : Add the HTTP server, health and graceful shutdown
- **cli** : Add the serve command
- **bench** : Add the scripted benchmark harness
- **core** : Add compiled configuration with hot reload
- **cli** : Add serve --config and config validate
- **bench** : Add the reload soak proof
- **schema** : Add the canonical response type
- **core** : Add request context, hooks and pipeline
- **core** : Declare the hook chain in the configuration
- **core** : Add weighted key selection with 429 pauses
- **core** : Add retry classification, backoff and budget
- **schema** : Let the all-targets failure carry the last error
- **core** : Add alias routing and the fallback chain
- **core** : Add the four request timeouts
- **schema** : Share capabilities between routing and providers
- **providers** : Add the provider trait
- **conformance** : Add the provider conformance kit
- **providers** : Add the OpenAI chat completions provider
- **providers** : Add Anthropic, Gemini and OpenAI-compatible providers
- **schema** : Add embeddings types and stable error metadata
- **providers** : Add embeddings translation and provider base urls
- **gateway** : Add the upstream client, normalized errors and OpenAI endpoints
- **gateway** : Add the native Anthropic messages endpoint
- **gateway** : Add the admin REST API v1 and generated OpenAPI
- **store** : Add SQLite storage with versioned migrations
- **observe** : Add the bounded asynchronous request log
- **observe** : Add Prometheus metrics and the /metrics endpoint
- **gateway** : Embed and serve the SvelteKit console
- **ui** : Add the SvelteKit console with i18n, theme, providers, routes and logs
- **gateway** : Record and expose the request log with cursor pagination
- **release** : Add cargo-dist, multi-arch image and verified npx launcher
- **core** : Generate the configuration JSON Schema and reference
- **bench** : Measure real gateway overhead and publish the first campaign

### Corrections

- **core** : Avoid the deprecated atomic fetch_update
- **providers** : Align the OpenAI-compatible provider with T1.12

### Sécurité

- **security** : Add Argon2id admin authentication and hashed API tokens
- **security** : Encrypt secrets at rest with AES-256-GCM and Secret<T>

### Documentation

- Add reference documents for buNtu
- Add agent instructions
- Add pull request template
- Point CLAUDE.md to AGENTS.md and reflect T0.2 state
- Record mock provider ceiling and protocol
- Add ADR-0002 canonical schema
- Add ADR-0003 to ADR-0007
- Add README and project governance files
- Explain the name buNtu
- Add the task tracking board
- Tick completed tasks in the task book
- Document the benchmark protocol and the local campaign
- Close T0.4 in the task tracking
- Close T1.2 in the task tracking
- Close T1.3 in the task tracking
- Close T1.4 in the task tracking
- Close T1.5 in the task tracking
- Close T1.6 in the task tracking
- Close T1.7 in the task tracking
- Close T1.8 in the task tracking
- **providers** : Document the OpenAI mapping
- Close T1.9 in the task tracking
- **providers** : Document the Anthropic, Gemini and compatible mappings
- Close T1.10 to T1.12 in the task tracking
- Record T1.13 to T1.16 and close E3 in the task tracking
- Require re-reading the task sheet before each task
- Record the provider pull request history
- Record T1.17 to T1.21 and close E4 in the task tracking
- Confirm the green CI for E3 and E4 in the task tracking
- Record T1.22 to T1.24 and close E5 in the task tracking
- Confirm the green CI for E5 in the task tracking
- Add the five-minute quickstart, provider guides and error FAQ
- Record T1.25 to T1.27 and close E6 in the task tracking

### Tests

- **schema** : Add OpenAI round-trip and passthrough tests
- **gateway** : Cover health, limits and graceful shutdown
- **core** : Cover configuration merge, validation and reload
- **core** : Cover pipeline order, short-circuit and hook errors
- **core** : Cover key selection statistics and pauses
- **core** : Cover retry classification and twenty percent budget
- **core** : Cover routing, fallback and the UC2 chaos scenario
- **core** : Cover timeouts, stream budgets and configuration overrides
- **conformance** : Add the fake provider fixtures
- **providers** : Cover OpenAI with unit tests and the conformance kit
- **conformance** : Generalise the battery to other providers
- **providers** : Cover Anthropic, Gemini and compatible providers
- **gateway** : Cover normalized errors and the OpenAI endpoints
- **gateway** : Cover the Anthropic endpoint, including cross-provider routing
- **gateway** : Cover the admin API and the OpenAPI diff
- **sdk** : Prove the endpoints with the official OpenAI, TypeScript and Anthropic SDKs
- **security** : Set 0600 on the master-key fixture for Linux
- **e2e** : Prove the console against a real gateway instance with Playwright and axe
- **e2e** : Replace secret-like test literals with explicit test data

### Maintenance

- Initialize repository
- Add gitignore and documentation checks
- Add Cargo workspace with 13 empty crates
- Add deny and nextest configuration
- Add GitHub Actions pipeline
- Add mock provider workspace member and dependencies
- Add Apache-2.0 license and notice
- Add issue templates and extend the pull request template
- Build the UI before Rust jobs and run the Playwright suite
- Validate docs, npx launcher and the Docker image
- **release** : Build the embedded console before dist build
- **release** : Build the embedded console before dist build
- **release** : Declare the console build through the dist build-setup hook
- **release** : Cd into ui inside the dist build-setup step

[0.1.0]: https://github.com/LordPhenixDeNetra/buNtu/compare/v0.0.1-rc.1...v0.1.0
[0.0.1-rc.1]: https://github.com/LordPhenixDeNetra/buNtu/releases/tag/v0.0.1-rc.1

