# rust-shop

Application e-commerce avec une API en Rust.

## Objectif : une app ultra performante

Le but est d'obtenir une application **vraiment très performante**. Elle doit
rester rapide avec des centaines de milliers de lignes en base, puis bien
au-delà, et avec de nombreuses relations entre les données (produits,
catégories, commandes, lignes de commande…).

Ce critère guide les choix techniques :

- **Rust** pour l'API : c'est un langage compilé, sans ramasse-miettes, avec une
  consommation mémoire faible et des temps de réponse stables.
- **Async de bout en bout** (tokio, axum, sqlx) : un seul processus gère des
  milliers de connexions simultanées sans créer un thread par requête.
- Les performances se jouent surtout **dans la base et dans la façon de
  l'interroger**, bien plus que dans le choix d'une bibliothèque. Voir les
  [règles de performance](#règles-de-performance).

## Statut des différentes parties

| Partie  | Statut                                                                                                                                                                      |
| ------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `api/`  | **Base définitive.** On la construit proprement pour la réutiliser telle quelle.                                                                                             |
| `front/` | **Temporaire.** Front Vite + React servant uniquement à développer et tester l'API. Le front définitif sera en **Next.js**. Il ne faut pas investir dans son architecture. |

## Structure du projet

```
rust-shop/
├── compose.yaml        # Les services Docker de dev (api, database, front)
├── .env                # Variables d'environnement (UID/GID, RUST_LOG, identifiants Postgres…), non versionné
├── bash_aliases.sh     # Raccourcis pour lancer les commandes dans les conteneurs
├── api/
│   ├── Dockerfile      # Image de dev Rust
│   └── application/    # Le projet Cargo (monté dans /app dans le conteneur)
└── front/
    ├── Dockerfile      # Image de dev Node + pnpm
    └── application/    # Le projet Vite (monté dans /app dans le conteneur)
```

Chaque partie suit le même schéma : un `Dockerfile` à la racine du dossier et le
code dans `application/`. Seul `application/` est monté dans le conteneur, ce
qui garde le code séparé de la configuration Docker.

## Environnement de dev (Docker)

Tout tourne dans Docker : rien à installer sur la machine hôte à part Docker.

### Principes communs aux services

- **Le code est monté depuis l'hôte (bind mount)** : tu édites les fichiers
  normalement et le conteneur voit les changements immédiatement.
- **`command: sleep infinity`** : le conteneur reste allumé sans rien lancer. On
  exécute soi-même les commandes (`cargo run`, `pnpm dev`…) dans le conteneur.
  On garde ainsi la main sur ce qui tourne, comme en local.
- **`init: true`** : un mini-processus init rend l'arrêt (`docker compose down`)
  immédiat.
- **Même UID/GID que l'hôte** (`USER_UID` / `USER_GID` dans `.env`) : les
  fichiers créés par le conteneur (Cargo.lock, node_modules…) appartiennent à
  ton utilisateur, et non à root.
- **Volumes nommés pour les caches** : les dépendances téléchargées et les
  artefacts de compilation survivent à la recréation des conteneurs.

### Service `api` (Rust)

- Image `rust:1-slim` (toolchain stable officielle).
- `CARGO_TARGET_DIR=/cargo-target` : la compilation se fait **hors du bind
  mount**, dans un volume nommé (`api-target`). C'est plus rapide et le dossier
  du code reste propre.
- `api-cargo-registry` : un volume qui sert de cache des crates téléchargées.
- Port **8080**. On a retenu 8080 parce que c'est le port courant d'un backend
  et qu'il ne provoque pas de conflit avec les outils JS, qui utilisent souvent
  3000.
- Le serveur doit écouter sur **`0.0.0.0`** et non sur `127.0.0.1`. Le port
  publié par Docker arrive sur l'interface réseau du conteneur, pas sur son
  `localhost`.
- `depends_on` avec `condition: service_healthy` : l'api ne démarre qu'une fois
  Postgres prêt à accepter des connexions.

### Service `database` (PostgreSQL)

- Image officielle `postgres:18`.
- **Tous les identifiants sont dans `.env`** (`POSTGRES_USER`,
  `POSTGRES_PASSWORD`, `POSTGRES_DB`). `compose.yaml` ne fait que les lire avec
  `${...}` : aucun secret n'est écrit en dur.
- `DATABASE_URL` (dans `.env`) : l'URL de connexion utilisée par l'api et par
  sqlx. L'hôte est `database`, le nom du service, car les conteneurs se joignent
  entre eux par leur nom de service.
- Volume nommé **`database-data`**, monté sur `/var/lib/postgresql` : les
  données survivent à la recréation du conteneur. Depuis Postgres 18, on monte
  ce dossier et non plus `.../data`.
- Les identifiants ne sont appliqués qu'**au premier démarrage**, quand le
  volume est vide. Pour les changer ensuite, il faut `docker compose down -v`,
  ce qui **efface les données**.
- Un **healthcheck** (`pg_isready`) indique quand Postgres est réellement prêt.
  C'est sur lui que s'appuie le `depends_on` de l'api.
- Port **5432** publié sur l'hôte, pour s'y connecter avec un client SQL
  (DBeaver, psql…).

### Service `front` (Vite, temporaire)

- Image `node:24-slim`. L'utilisateur `node` de l'image reçoit l'UID/GID de
  l'hôte.
- **pnpm** comme package manager. Il est installé via corepack, l'outil fourni
  avec Node. Le binaire natif de pnpm est téléchargé dès le build pour ne pas
  être retéléchargé à chaque recréation du conteneur.
- `front-pnpm-store` : un volume qui sert de cache des paquets pnpm.
- Port **5173**. `server.host: true` dans `vite.config.ts` fait écouter Vite sur
  toutes les interfaces, pour la même raison que l'API.

### Commandes

```bash
source bash_aliases.sh   # charge les alias ci-dessous

istart                   # docker compose up -d
icargo <cmd>             # cargo dans le conteneur api   (ex : icargo run)
ipnpm <cmd>              # pnpm dans le conteneur front  (ex : ipnpm dev)
```

- API : `icargo run` → http://localhost:8080
- Front : `ipnpm dev` → http://localhost:5173
- Base : `localhost:5432` depuis l'hôte, `database:5432` depuis les conteneurs

## Stack de l'API

| Brique      | Rôle                                                                                                                                                                                                  |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **axum**    | Framework web (routes, handlers, extracteurs). Maintenu par l'équipe tokio.                                                                                                                            |
| **tokio**   | Runtime async : exécute les `async fn`, fournit les I/O réseau. Indispensable à axum. `#[tokio::main]` démarre le runtime.                                                                              |
| **sqlx** *(prévu)* | Accès à la base en **SQL écrit à la main**, async, avec des requêtes vérifiées à la compilation (`query!`, `query_as!`). Pool de connexions et migrations intégrés.                              |
| **PostgreSQL** | Base de données. Elle gère sans difficulté des dizaines de millions de lignes avec de bons index.                                                                                     |

### Pourquoi sqlx plutôt qu'un ORM

- Écrire le SQL soi-même permet de **contrôler exactement** ce qui est chargé :
  les jointures, les colonnes, les agrégations. C'est souvent plus performant
  que le chargement automatique des relations d'un ORM.
- La vérification à la compilation détecte les erreurs de colonne ou de type
  avant l'exécution.
- sqlx n'est pas le plus rapide en benchmark brut (tokio-postgres et Diesel
  font un peu mieux), mais l'écart se mesure en microsecondes. Il est
  négligeable face au réseau et au temps d'exécution des requêtes dans
  Postgres.
- Pour les relations :
  - jointures SQL classiques ;
  - `json_agg` ou une seconde requête `WHERE id = ANY($1)` pour du un-à-plusieurs ;
  - `QueryBuilder` pour les filtres dynamiques du catalogue.

## Règles de performance

Ces règles comptent bien plus que le choix des bibliothèques :

1. **Index** sur toutes les colonnes filtrées, triées ou jointes. Vérifier les
   requêtes importantes avec `EXPLAIN ANALYZE`.
2. **Pagination par curseur** (`WHERE id > $1 LIMIT n`) plutôt que `OFFSET`,
   qui ralentit à mesure que l'on avance dans les pages.
3. **Jamais de N+1** : aucune requête SQL dans une boucle.
4. **Ne sélectionner que les colonnes utiles** : pas de `SELECT *` sur les
   listes.
5. **Pool de connexions** partagé via le state d'axum, et correctement
   dimensionné.
6. **Cache** (en mémoire ou Redis) pour les données souvent lues et rarement
   modifiées : catalogue, catégories.
7. **Recherche** : le full-text search de Postgres au début. Un moteur dédié
   (Meilisearch…) seulement si le besoin s'en fait sentir.

## Journal des décisions

- **Vite d'abord, Next.js ensuite** : le front Vite sert à avancer sur l'API.
  Le front final sera en Next.js. L'API doit donc être pensée comme une API
  indépendante, consommable par n'importe quel client.
- **pnpm** comme package manager pour le front.
- **Port 8080** pour l'API.
- **PostgreSQL 18** comme base de données, dans le service `database`, avec ses
  identifiants dans `.env`.
- **sqlx** envisagé pour l'accès aux données (pas encore installé).
