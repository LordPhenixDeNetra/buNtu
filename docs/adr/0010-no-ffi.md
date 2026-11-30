# ADR-0010 — Pas de mode bibliothèque C/FFI : un binaire séparé, joint en HTTP

- **Statut :** accepté
- **Date :** 30 novembre 2026
- **Contexte :** cahier des charges, annexe C (question ouverte « Faut-il un mode bibliothèque
  C/FFI pour Python et Node, ou les SDK HTTP suffisent-ils ? »), objectif O6 (remplacement
  direct), FR-EXT-5 (SDK d'administration), [feuille de route SDK](../feuille-de-route-sdk.md).

## Contexte

buNtu est un binaire Rust qui expose une API HTTP compatible OpenAI et Anthropic, une API
d'administration (`/admin/v1/*`, décrite par `openapi.json`) et une console. Pour un
développeur Python ou Node, lancer et surveiller un serveur à côté de son application est un
frein, surtout pour un premier essai.

Deux façons de lever ce frein :

1. **Mode bibliothèque** : compiler une partie de buNtu en module natif, chargé directement par
   Python (FFI, PyO3) ou Node (N-API), et appelé sans HTTP.
2. **Binaire séparé lancé pour l'utilisateur** : le paquet du langage embarque le binaire
   buNtu, le démarre en arrière-plan et rend son adresse. Les appels passent par les SDK
   officiels d'OpenAI et d'Anthropic, en HTTP local.

## Décision

**Pas de mode bibliothèque.** buNtu reste un programme séparé, joint en HTTP :

- **Appeler les modèles** : les SDK officiels de chaque langage, en changeant seulement l'URL de
  base ([langages](../langages.md)).
- **Ne pas avoir de serveur à gérer** : le paquet du langage embarque le binaire signé et le
  démarre en sous-processus, sur un port libre, puis l'arrête à la sortie.
  - Node : c'est déjà le cas (`npx @buntuu/cli`).
  - Python : un paquet qui embarque le binaire, comme `ruff` ou `uv`, et une fonction `serve()`.
- **Administrer** : des SDK HTTP légers générés depuis `openapi.json` (T4.4, FR-EXT-5).

## Raisons

- **La passerelle n'a de sens que partagée.** Clés des fournisseurs, budgets, journal, replis
  et statistiques sont centralisés pour toutes les applications. Une copie embarquée par
  processus donnerait une configuration, une base SQLite et un journal par application.
- **Aucun gain de vitesse mesurable.** Le cahier fixe un surcoût de la passerelle de 20 µs (P50)
  et 100 µs (P99) (NFR-PERF-1), pour des réponses de fournisseurs de 0,5 à 3 s. Un aller-retour
  HTTP local reste du même ordre que ce budget : il est invisible devant la latence d'un modèle.
  Le travail de buNtu (routage, traduction, flux, réessais) reste du Rust natif, dans son propre
  processus et sur tous les cœurs. Il n'est pas soumis au GIL de Python ni à la boucle
  d'événements de Node, ce qui serait le cas d'un module chargé dans ces processus.
- **Coût de maintenance disproportionné pour un projet porté par une personne.** Il faudrait :
  - des paquets natifs par plateforme et par version de Python ou de Node ;
  - faire cohabiter tokio avec la boucle d'événements de l'hôte ;
  - gérer des plantages natifs qui feraient tomber l'application hôte ;
  - multiplier la matrice de CI.
- **Sécurité.** Les clés des fournisseurs et la clé maître vivent aujourd'hui dans un seul
  processus isolé ; en bibliothèque, elles seraient copiées dans la mémoire de chaque
  application.

## Alternatives écartées

- **Interface C (`cdylib` + en-têtes)** : la plus coûteuse à maintenir, avec des liaisons à écrire
  pour chaque langage. Elle cumule tous les inconvénients ci-dessus.
- **PyO3 / napi-rs sur tout buNtu** : même perte du partage, même cohabitation délicate avec
  l'hôte.
- **SDK HTTP « maison » pour appeler les modèles** : inutile, les SDK officiels fonctionnent tels
  quels (objectif O6, vérifié en CI par le job `sdk`).

## Critères de réouverture

On ne reconsidère un mode bibliothèque que sur une **demande mesurée**, par exemple des
utilisateurs bloqués dans un environnement qui interdit de lancer un sous-processus (certaines
fonctions serverless). Le cas échéant, on n'expose que le cœur de traduction et de routage
(`buntu-core`, sans stockage), via PyO3 et napi-rs, jamais une interface C ; un nouvel ADR
remplace alors celui-ci.

## Conséquences

- La question ouverte de l'annexe C du cahier est fermée et renvoie vers cet ADR.
- La [feuille de route SDK](../feuille-de-route-sdk.md) porte la suite :
  - langages ajoutés au job `sdk` ;
  - paquet Python qui embarque le binaire, avec `serve()` ;
  - `serve()` côté Node ;
  - SDK d'administration TypeScript et Python.
- Chaque nouveau canal de distribution (PyPI, Homebrew…) réutilise les binaires signés de la
  release ; aucune compilation spécifique au langage.
