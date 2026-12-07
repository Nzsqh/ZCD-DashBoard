-- ZCD Analytics : base communautaire des builds (Supabase / PostgreSQL).
-- À coller dans Supabase > SQL Editor > New query, puis Run. Rejouable sans risque.
--
-- Principe : personne n'écrit directement dans la table. Les joueurs passent par trois fonctions
-- (publier, supprimer le sien, signaler) qui vérifient tout. La lecture passe par une vue qui cache
-- les builds masqués ou trop signalés, et ne montre jamais les jetons ni les adresses.

create extension if not exists pgcrypto with schema extensions;

create table if not exists public.builds (
  id          bigint generated always as identity primary key,
  created_at  timestamptz not null default now(),
  player      text not null check (char_length(player) between 2 and 24),
  weapon      text not null check (weapon in ('Pistol','Deagle','SCAR','AK47','M16','P90','LMG','Barrett','Pumpgun','SPAS-12')),
  skin        text check (skin is null or char_length(skin) <= 32),
  rarity      text not null check (rarity in ('Common','Uncommon','Rare','Epic','Legendary','Mythic','Ancient','Celestial',
                                              'Immortal','Suprême','Éternel','Divin','Cosmic','Transcendant','Ethereal')),
  role        text not null default 'boss' check (role in ('boss','farm','hybrid')),
  stats       jsonb not null,
  note        text check (note is null or char_length(note) <= 140),
  app_version text check (app_version is null or char_length(app_version) <= 24),
  token_hash  text not null,
  ip_hash     text,
  reports     int not null default 0,
  hidden      boolean not null default false
);
create index if not exists builds_recent on public.builds (created_at desc);
create index if not exists builds_ip on public.builds (ip_hash, created_at desc);

create table if not exists public.build_reports (
  build_id bigint not null references public.builds(id) on delete cascade,
  ip_hash  text not null,
  primary key (build_id, ip_hash)
);

-- Aucun accès direct : seules les fonctions ci-dessous et la vue sont ouvertes.
alter table public.builds enable row level security;
alter table public.build_reports enable row level security;
revoke all on public.builds, public.build_reports from anon, authenticated;

-- Stats acceptées et bornes raisonnables (un chiffre absurde est refusé).
create or replace function public.zcd_valid_stats(s jsonb) returns boolean
language plpgsql immutable set search_path = public as $$
declare k text; v jsonb; n numeric;
  lim constant jsonb := '{"damage":1e30,"fire_rate":20000,"magazine":100000,"reload":60,"crit_chance":100,
    "crit_damage":100000,"double_shot":100000,"giant_slayer":1000000,"accuracy":1000,"bounce":100000,
    "piercing":100000,"drop_chance":100000,"gold_drop":100000}';
begin
  if jsonb_typeof(s) <> 'object' or not (s ? 'damage') or not (s ? 'fire_rate') then return false; end if;
  for k, v in select * from jsonb_each(s) loop
    if not (lim ? k) or jsonb_typeof(v) <> 'number' then return false; end if;
    n := v::text::numeric;
    if n < 0 or n > (lim ->> k)::numeric then return false; end if;
  end loop;
  return (s ->> 'damage')::numeric > 0 and (s ->> 'fire_rate')::numeric > 0;
end $$;

-- Empreinte de l'adresse du joueur (jamais stockée en clair), pour limiter le spam.
create or replace function public.zcd_ip_hash() returns text
language sql stable set search_path = public, extensions as $$
  select encode(digest(coalesce(split_part(
    coalesce(current_setting('request.headers', true)::json ->> 'x-forwarded-for', 'local'), ',', 1), 'local')
    || ':zcd', 'sha256'), 'hex')
$$;

create or replace function public.publish_build(
  p_player text, p_weapon text, p_rarity text, p_stats jsonb, p_token text,
  p_skin text default null, p_role text default 'boss', p_note text default null, p_version text default null)
returns bigint language plpgsql security definer set search_path = public, extensions as $$
declare ip text := zcd_ip_hash(); th text; new_id bigint;
begin
  if p_token is null or p_token !~ '^[0-9a-f]{64}$' then raise exception 'jeton invalide'; end if;
  if not zcd_valid_stats(p_stats) then raise exception 'stats invalides'; end if;
  if (select count(*) from builds where ip_hash = ip and created_at > now() - interval '1 hour') >= 5 then
    raise exception 'trop de publications, réessaie dans une heure';
  end if;
  th := encode(digest(p_token, 'sha256'), 'hex');
  if (select count(*) from builds where token_hash = th) >= 30 then raise exception 'limite de 30 builds atteinte'; end if;
  insert into builds (player, weapon, skin, rarity, role, stats, note, app_version, token_hash, ip_hash)
  values (btrim(p_player), p_weapon, nullif(btrim(p_skin), ''), p_rarity, coalesce(p_role, 'boss'), p_stats,
          nullif(btrim(p_note), ''), p_version, th, ip)
  returning id into new_id;
  return new_id;
end $$;

create or replace function public.delete_build(p_id bigint, p_token text) returns boolean
language plpgsql security definer set search_path = public, extensions as $$
begin
  delete from builds where id = p_id and token_hash = encode(digest(coalesce(p_token, ''), 'sha256'), 'hex');
  return found;
end $$;

-- Trois signalements de trois adresses différentes masquent le build (tu peux le réafficher dans la table).
create or replace function public.report_build(p_id bigint) returns boolean
language plpgsql security definer set search_path = public, extensions as $$
begin
  insert into build_reports (build_id, ip_hash) values (p_id, zcd_ip_hash()) on conflict do nothing;
  if found then update builds set reports = reports + 1 where id = p_id; end if;
  return found;
end $$;

revoke all on function public.publish_build(text,text,text,jsonb,text,text,text,text,text) from public;
revoke all on function public.delete_build(bigint,text) from public;
revoke all on function public.report_build(bigint) from public;
grant execute on function public.publish_build(text,text,text,jsonb,text,text,text,text,text) to anon, authenticated;
grant execute on function public.delete_build(bigint,text) to anon, authenticated;
grant execute on function public.report_build(bigint) to anon, authenticated;

create or replace view public.builds_public as
  select id, created_at, player, weapon, skin, rarity, role, stats, note, app_version
  from public.builds where not hidden and reports < 3;
grant select on public.builds_public to anon, authenticated;

-- Les deux builds partagés sur Discord (Ethereal, 7 décembre 2026).
insert into public.builds (player, weapon, skin, rarity, role, stats, note, token_hash, created_at)
select * from (values
  ('Discord', 'Barrett', 'Frostbite', 'Ethereal', 'boss',
   '{"damage":14182418,"fire_rate":1416,"magazine":43,"reload":0.32,"accuracy":87,"crit_chance":100,"crit_damage":23.26,"double_shot":256,"bounce":320,"giant_slayer":1751}'::jsonb,
   'Capture Discord', 'seed', timestamptz '2026-12-07 22:47+01'),
  ('Discord', 'Deagle', 'Galaxy', 'Ethereal', 'boss',
   '{"damage":6369372,"fire_rate":4427,"magazine":61,"reload":0.16,"accuracy":45,"crit_chance":100,"crit_damage":23.26,"double_shot":768,"giant_slayer":1751}'::jsonb,
   'Capture Discord', 'seed', timestamptz '2026-12-07 22:47+01')
) v where not exists (select 1 from public.builds where token_hash = 'seed');
