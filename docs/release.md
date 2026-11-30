# Versions et releases

Procédure de publication de buNtu. Règles : cahier §12 ; outillage : [ADR-0009](adr/0009-versions.md).

## Règles de version

- **SemVer strict** (`MAJEUR.MINEUR.CORRECTIF`), une seule version pour tout le dépôt : workspace
  Cargo, dépendances internes et lanceur npm (`npx/package.json`). `node scripts/release.mjs
  check` le vérifie, en CI à chaque PR.
- **Avant 1.0**, une mineure (`0.x.0`) peut casser l'API ou la configuration ; elle est alors
  accompagnée d'un guide de migration dans le CHANGELOG. Un correctif (`0.x.y`) ne casse jamais.
- **À partir de 1.0** : API HTTP publique et format de configuration stables sur toute la série
  1.x ; une dépréciation est annoncée au moins deux mineures à l'avance.
- **Pré-releases** : `X.Y.Z-alpha.N` (fonctionnalités incomplètes), `X.Y.Z-rc.N` (candidate).
  cargo-dist les publie comme *pre-release* GitHub, d'après le numéro de version.
- **Rythme visé** : un correctif quand nécessaire, une mineure toutes les 6 à 8 semaines.
- **Support** : dernière mineure, plus les correctifs de sécurité sur la précédente pendant 3 mois.

Jalons (cahier §14) : **v0.1** alpha publique (OpenAI, Anthropic, compatibles OpenAI) ;
**v0.5** MVP ; **v1.0** premier engagement de stabilité.

## Ce qui est automatique

Un tag `vX.Y.Z` poussé sur GitHub déclenche :

1. **Release** (`release.yml`, généré par cargo-dist) : binaires Linux x86-64/ARM64 (musl),
   macOS ARM64 et Windows x86-64, installateurs shell et PowerShell, sommes SHA-256, release
   GitHub avec les notes reprises de `CHANGELOG.md`.
2. **Release delivery** (`release-delivery.yml`, à la fin de Release) : image multi-arch
   (amd64, arm64) sur GHCR avec SBOM et provenance, signature cosign, binaires bruts pour le
   lanceur npm, test de fumée du binaire publié (`--version`, `/ready`), publication de
   `npx @buntuu/cli` par publication de confiance npm (OIDC, aucun jeton stocké).

   Tags de l'image `ghcr.io/lordphenixdenetra/buntu` :

   | Version | Tags |
   | --- | --- |
   | finale `vX.Y.Z` | `X.Y.Z`, `X.Y`, `X`, `vX.Y.Z`, `latest` |
   | pré-release `vX.Y.Z-rc.N` | `X.Y.Z-rc.N`, `vX.Y.Z-rc.N` (jamais `latest`) |

   Paquet npm `@buntuu/cli` (organisation npm `buntuu` ; le nom `buntu` seul est refusé par npm,
   jugé trop proche de `bun`) : une version finale part sous l'étiquette `latest`, une
   pré-release sous `next` (`npx @buntuu/cli@next`).

   Prérequis npm (une seule fois) : organisation `buntuu` créée, et dans les paramètres du
   paquet `@buntuu/cli`, section *Trusted Publisher* : GitHub Actions, utilisateur
   `LordPhenixDeNetra`, dépôt `buNtu`, workflow `release-delivery.yml`
   ([doc npm](https://docs.npmjs.com/trusted-publishers)). Le secret `NPM_TOKEN` n'est plus
   utilisé.

   Paquet Python `buntuu` ([ADR-0010](adr/0010-no-ffi.md)) : quatre roues (Linux x86-64 et
   ARM64, macOS ARM64, Windows x86-64) construites par `python/build_wheels.py` à partir des
   binaires signés de la release (sommes vérifiées), puis publiées sur PyPI par publication de
   confiance. Une pré-release `X.Y.Z-rc.N` devient `X.Y.ZrcN` (PEP 440) et n'est installée
   qu'avec `pip install --pre`.

   Prérequis PyPI (une seule fois) : sur pypi.org, *Your account* → *Publishing* → *Add a new
   pending publisher* : projet `buntuu`, propriétaire `LordPhenixDeNetra`, dépôt `buNtu`,
   workflow `release-delivery.yml`, environnement `pypi`
   ([doc PyPI](https://docs.pypi.org/trusted-publishers/creating-a-project-through-oidc/)).
   Un éditeur en attente ne réserve pas le nom : le projet n'existe qu'après la première
   publication.

crates.io n'est **pas** publié pour l'instant (décision du 2026-11-08 : un nom publié ne se
libère pas, on attend la validation du nom, T0.1).

## Publier une version

### 1. Prérequis (bloquants)

- [ ] `main` est verte en CI.
- [ ] **Avant la v0.1.0 : nom validé (T0.1, [ADR-0001](adr/0001-nom.md))** — recherche de marques
  faite, risque « Ubuntu » tranché.
- [ ] Mineure : campagne de benchmark macro passée (cahier §11), sans recul > 10 %.
- [ ] `docs/status.md` et la case du cahier à jour pour les tâches livrées.

### 2. Préparer (sur une branche `release/vX.Y.Z`)

```sh
git switch main && git pull
git switch -c release/vX.Y.Z
node scripts/release.mjs bump X.Y.Z    # versions, Cargo.lock, CHANGELOG.md (git-cliff)
```

Relire `CHANGELOG.md` : reformuler si besoin, ajouter le guide de migration d'une mineure qui
casse. `git-cliff` s'installe avec `cargo install git-cliff --locked`.

Ouvrir la PR `chore(release): vX.Y.Z` et la fusionner quand la CI est verte.

### 3. Taguer (après fusion)

```sh
git switch main && git pull
node scripts/release.mjs check vX.Y.Z
git tag -a vX.Y.Z -m "vX.Y.Z"
git push origin vX.Y.Z
```

### 4. Vérifier

- [ ] Workflows **Release** puis **Release delivery** verts.
- [ ] Release GitHub : 5 archives, sommes `.sha256` et leurs signatures `.sigstore.json`.
- [ ] `docker run --rm ghcr.io/lordphenixdenetra/buntu:X.Y.Z --version`.
- [ ] `npx @buntuu/cli@X.Y.Z --version` (si le lanceur npm est publié).
- [ ] `pip install buntuu==X.Y.Z` puis `buntu --version` (paquet Python).
- [ ] `docs/status.md` : ligne de la release dans l'historique.

## Correctif et retrait

- **Correctif** : brancher depuis le tag (`git switch -c release/vX.Y.(Z+1) vX.Y.Z`), corriger,
  puis suivre la même procédure. Le correctif est aussi porté sur `main`.
- **Release défectueuse** : ne jamais réutiliser un numéro. Publier un correctif ; marquer la
  release GitHub fautive comme *pre-release* avec un avertissement en tête des notes.
- **Tag poussé par erreur** (workflow pas encore terminé) : annuler le workflow, puis
  `git push --delete origin vX.Y.Z` et supprimer la release brouillon.

## Dépannage

Pannes déjà rencontrées, avec leur remède. Une relance se fait depuis la page du workflow
(*Re-run failed jobs*) ou avec `gh run rerun <id> --failed`.

- **« Install dist » échoue : `curl: (22) The requested URL returned error: 618`** (job `plan`
  du workflow Release, sur une PR ou sur un tag).
  - **Cause probable** : GitHub refuse par moments le téléchargement anonyme de l'installateur
    de cargo-dist depuis les machines partagées d'Actions. C'est apparu le 2026-11-30 au soir
    (3 fois sur 3 PR), jamais avant, sans incident déclaré sur githubstatus.com.
  - **Remède** : relancer le job, ce qui a suffi à chaque fois.
  - `release.yml` est généré par cargo-dist et aucune option ne modifie cette étape. Si le
    problème persiste plusieurs jours, deux pistes :
    - `pr-run-mode = "skip"` dans `dist-workspace.toml` : plus de plan sur les PR ;
    - `allow-dirty = ["ci"]` pour ajouter des nouvelles tentatives à la main. La
      documentation de cargo-dist le déconseille, car le fichier ne serait plus mis à jour.
- **Release sans archives ni installateurs** : les jobs `build-*` sont sautés et le journal du
  `plan` contient « Skip output 'val' since it may contain secret » (v0.2.0).
  - **Cause** : un texte des notes de version, par exemple « Bearer » suivi d'un mot, est
    masqué comme un secret par GitHub. La sortie du plan, qui contient ces notes, est alors
    supprimée.
  - **Prévention** : `node scripts/release.mjs check vX.Y.Z` refuse désormais ce texte, avant
    le tag et dans Release delivery.
  - **Remède** : si la release est déjà partie, publier un correctif, puisqu'un numéro ne se
    réutilise pas.
- **Un job de Release delivery a échoué** :
  - si le workflow n'a pas changé, relancer seulement ce job ;
  - si le workflow a été corrigé depuis, une relance reprendrait l'ancienne version du fichier.
    Pour le paquet Python, utiliser alors
    `gh workflow run release-delivery.yml -f tag=vX.Y.Z -f python_only=true` après la fusion
    du correctif (v0.3.0). Ce mode ne reconstruit pas les binaires et ne republie ni l'image
    ni npm.
- **npm ou PyPI a déjà publié le numéro** : ces registres refusent de republier une version,
  même après dépublication. On ne refait donc jamais un numéro déjà publié : on publie un
  correctif `vX.Y.(Z+1)` (v0.2.0).
