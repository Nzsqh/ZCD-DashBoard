# Community database / Base communautaire

**English** · [Français](#français)

The **Players** page lists builds published by players, with their boss DPS calculated in the app from the published stats (a published DPS is never trusted). It runs on a free [Supabase](https://supabase.com) project that the repository owner sets up once.

## Setup (once, by the repository owner)

1. Create a free account and a new project on [supabase.com](https://supabase.com). Any region; keep the database password for yourself.
2. In the project, open **SQL Editor → New query**, paste the whole of [`supabase/schema.sql`](../supabase/schema.sql) and click **Run**. Running it again later is safe.
3. Open **Project Settings → API** and copy the **Project URL** and the **publishable** key (`sb_publishable_…`, or the older **anon public** key).
4. Paste them into [`ui/src/lib/community.config.ts`](../ui/src/lib/community.config.ts), commit, and build the app again.

The anon key is meant to be public. It can't touch the table directly: it can only read the public list and call three functions (publish, delete your own build, report).

## What protects the database

| Risk | Protection |
|---|---|
| Absurd or fake numbers | Each stat is checked against limits (Crit Chance ≤ 100 %, known stat names only, known weapons and rarities) |
| Spam | 5 publications per hour per connection, 30 builds per computer |
| Someone deleting your build | Each computer gets a secret token; only its hash is stored, and only that token can delete the build |
| Bad builds | 3 reports from 3 different connections hide a build. You can show it again in **Table Editor → builds** (`hidden`, `reports`) |
| Privacy | No account, no Roblox login. Only the name the player types is public. Connection addresses are stored hashed, never in clear |

## Moderation

In Supabase, **Table Editor → builds**: set `hidden` to true to hide a build, or delete the row. `reports` counts reports; set it back to 0 to show a reported build again.

---

## Français

La page **Joueurs** liste les builds publiés par les joueurs. Leur DPS boss est calculé dans l'appli à partir des stats publiées : un DPS envoyé n'est jamais cru sur parole. Tout repose sur un projet [Supabase](https://supabase.com) gratuit, créé une fois par le propriétaire du dépôt.

### Mise en place (une fois)

1. Crée un compte gratuit et un nouveau projet sur [supabase.com](https://supabase.com). N'importe quelle région ; garde le mot de passe de la base pour toi.
2. Dans le projet, ouvre **SQL Editor → New query**, colle tout le fichier [`supabase/schema.sql`](../supabase/schema.sql) et clique sur **Run**. Le relancer plus tard ne casse rien.
3. Ouvre **Project Settings → API** et copie la **Project URL** et la clé **publishable** (`sb_publishable_…`, ou l'ancienne clé **anon public**).
4. Colle-les dans [`ui/src/lib/community.config.ts`](../ui/src/lib/community.config.ts), commit, puis reconstruis l'appli.

La clé anon est faite pour être publique. Elle ne peut pas toucher la table directement : seulement lire la liste publique et appeler trois fonctions (publier, supprimer son propre build, signaler).

### Ce qui protège la base

| Risque | Protection |
|---|---|
| Chiffres absurdes ou inventés | Chaque stat est vérifiée (Crit Chance ≤ 100 %, seulement des stats, armes et raretés connues) |
| Spam | 5 publications par heure et par connexion, 30 builds par ordinateur |
| Quelqu'un qui supprime ton build | Chaque ordinateur a un jeton secret ; seule son empreinte est stockée, et seul ce jeton peut supprimer le build |
| Mauvais builds | 3 signalements venant de 3 connexions différentes masquent un build. Tu peux le réafficher dans **Table Editor → builds** (`hidden`, `reports`) |
| Vie privée | Pas de compte, pas de connexion Roblox. Seul le pseudo tapé par le joueur est public. Les adresses de connexion sont stockées sous forme d'empreinte, jamais en clair |

### Modération

Dans Supabase, **Table Editor → builds** : mets `hidden` à true pour masquer un build, ou supprime la ligne. `reports` compte les signalements ; remets-le à 0 pour réafficher un build signalé.
