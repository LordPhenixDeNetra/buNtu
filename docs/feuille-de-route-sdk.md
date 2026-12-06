# Feuille de route : SDK et langages

Suivi des décisions et travaux sur l'usage de buNtu depuis les langages de programmation. On coche
une case quand le travail est fusionné, avec la PR ou la date. Origine : discussion du 2026-11-30
sur la question ouverte du cahier (mode bibliothèque C/FFI ou SDK HTTP).

**Principe retenu** : buNtu reste **un programme séparé**, joint en HTTP.
- **Pour appeler les modèles**, on utilise les SDK officiels d'OpenAI ou d'Anthropic en changeant
  seulement l'adresse : aucun SDK buNtu.
- **Pour l'administration**, de petits SDK générés depuis `openapi.json`.
- **Pour ne pas avoir de serveur à gérer**, le paquet du langage lance le binaire en arrière-plan.

Le surcoût par requête est négligeable, une fraction de milliseconde face aux centaines de
millisecondes d'un modèle.

## 1. Décision : pas de mode bibliothèque (FFI)

- [x] Analyse et recommandation (2026-11-30). Pas de FFI :
  - perte du partage des clés, du journal et des budgets entre applications ;
  - aucun gain de vitesse mesurable ;
  - lourde matrice de paquets natifs ;
  - cohabitation avec le GIL de Python et la boucle de Node ;
  - secrets copiés dans chaque application.
- [x] **[ADR-0010](adr/0010-no-ffi.md) « Pas de mode bibliothèque FFI »** (2026-11-30), avec les raisons, l'alternative et les
  critères de réouverture. Réouverture seulement sur demande mesurée, par exemple un
  environnement qui ne peut pas lancer de sous-processus. Le cas échéant : PyO3 et napi-rs sur
  `buntu-core` seul, sans interface C.
- [x] Question ouverte du [cahier des charges](cahier-des-charges.md) (annexe C) fermée, avec
  renvoi vers l'ADR (2026-11-30).

## 2. Appeler les modèles depuis n'importe quel langage

- [x] Page [Appeler buNtu depuis n'importe quel langage](langages.md) : Python, TypeScript,
  Go, Java, C#, HTTP (2026-11-30).
- [x] SDK officiels OpenAI (Python, TypeScript) et Anthropic (Python) vérifiés en CI, job `sdk`
  (T1.13, T1.14).
- [x] SDK Anthropic TypeScript ajouté au job `sdk` (2026-11-30) : réponse et flux
  (`tests/sdk/ts/test_anthropic.mjs`).
- [x] SDK OpenAI **Go** ajouté au job `sdk` (2026-11-30) : réponse, flux, embeddings et
  liste des modèles (`tests/sdk/go`).
- [x] SDK OpenAI **Java** ajouté au job `sdk` (2026-12-05) : réponse, flux, embeddings et liste
  des modèles (`tests/sdk/java`, JUnit 5).
- [x] SDK OpenAI **.NET** ajouté au job `sdk` (2026-12-05) : mêmes vérifications
  (`tests/sdk/dotnet`).
- [x] Point d'entrée natif Google GenAI `/genai/{v1,v1beta}/models/...` (T3.19 partielle, 2026-12-05) :
  SDK officiels `google-genai` (Python) et `@google/genai` (TypeScript) vérifiés au job `sdk`
  (FR-API-4).

## 3. Lancer buNtu sans serveur à gérer

- [x] **Node** : `npx @buntuu/cli` télécharge le binaire signé et le lance (T1.25, v0.1.3).
- [x] **Python : nom du paquet `buntuu`** (décidé le 2026-11-30, comme l'organisation npm ;
  `buntu` est déjà pris sur PyPI par un fournisseur OAuth).
- [x] **Python : paquet qui embarque le binaire** (`python/`, 2026-11-30) :
  - roues par plateforme, construites depuis les binaires signés de la release (sommes
    vérifiées), sans recompilation ;
  - version tirée du tag (PEP 440 pour les pré-releases) ;
  - publication par le job `pypi` de `release-delivery.yml`, avec la publication de confiance
    PyPI, sans jeton stocké.
- [x] **Python : `serve()`** (2026-11-30) : démarre buNtu sur un port libre, attend `/ready`,
  rend `base_url` et l'arrête à la sortie. Testé en CI avec un appel du SDK `openai`.
- [x] **Python : première publication sur PyPI** : `buntuu` 0.3.0 (2026-11-30), vérifié par
  `pip install buntuu==0.3.0` puis `serve()` sous Windows et Linux.
- [x] **Node : `serve()`** exposé par `@buntuu/cli` (2026-11-30), même contrat qu'en Python ;
  testé en CI contre le vrai binaire (`npx/test/serve.test.mjs`). Publié à la prochaine
  release.
- [ ] À la demande des utilisateurs seulement : Homebrew, Scoop ou winget ; crates.io après la
  validation du nom (T0.1). Docker et les installateurs shell et PowerShell couvrent déjà tous
  les langages.

## 4. SDK d'administration (T4.4, FR-EXT-5)

Pour automatiser la configuration (fournisseurs, clés, routes, journal, statistiques) sans la
console.

- [x] **TypeScript** (2026-12-05) : `@buntuu/cli/admin`, dans le paquet npm existant. Types
  générés depuis `openapi.json` par `openapi-typescript` (comme la console), `fetch` natif sans
  dépendance, authentification `Bearer`, pagination par curseur (`list()`) et erreurs typées
  par `error.code` (`AdminError`). Types vérifiés par `tsc` et client testé contre buNtu au job
  `sdk`.
- [x] **Python** (2026-12-06) : `buntuu.admin`, dans le paquet existant. Mêmes principes
  (`Bearer`, `list()` par curseur, `AdminError` avec `code`), bibliothèque standard seulement ;
  réponses en `dict`. Testé contre buNtu au job `sdk`.
- [x] Documentation « générer un client pour un autre langage » depuis `openapi.json`
  (openapi-generator), sans maintenir d'autres SDK à la main (2026-12-06,
  [langages.md](langages.md#api-dadministration-depuis-un-autre-langage)). La spécification a
  d'abord été rendue valide pour les générateurs (#86) ; client Go généré et vérifié contre buNtu.

## Ordre conseillé

1. ~~ADR-0010 et fermeture de la question du cahier~~ : fait le 2026-11-30.
2. ~~Go dans le job `sdk`~~ : fait le 2026-11-30.
3. ~~Nom du paquet Python, paquet, `serve()` et publication sur PyPI~~ : faits le 2026-11-30.
4. ~~SDK d'administration TypeScript puis Python (T4.4, phase 4)~~ : faits le 2026-12-06.
5. Le reste à la demande.
