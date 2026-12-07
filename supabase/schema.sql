-- Community builds for ZCD Analytics (Supabase / PostgreSQL).
-- Paste into Supabase > SQL Editor > New query and run. Safe to run again after an update.
--
-- Nobody writes to the table directly. Players go through three functions (publish, delete their own build,
-- report) that check everything, and read through a view that hides reported builds, tokens and addresses.

create extension if not exists pgcrypto with schema extensions;

create table if not exists public.builds (
  id          bigint generated always as identity primary key,
  created_at  timestamptz not null default now(),
  player      text not null check (char_length(player) between 2 and 24),
  weapon      text not null check (weapon in ('Pistol','Deagle','SCAR','AK47','M16','P90','LMG','Barrett','Pumpgun','SPAS-12')),
  skin        text check (skin is null or char_length(skin) <= 32),
  rarity      text not null,
  role        text not null default 'boss' check (role in ('boss','farm','hybrid')),
  stats       jsonb not null,
  note        text check (note is null or char_length(note) <= 140),
  app_version text check (app_version is null or char_length(app_version) <= 24),
  token_hash  text not null,
  ip_hash     text,
  reports     int not null default 0,
  hidden      boolean not null default false
);
-- Screenshot of the weapon card, stored with the build as a small WebP data URL (about 300 KB at most).
alter table public.builds add column if not exists card text;
alter table public.builds drop constraint if exists builds_card_check;
alter table public.builds add constraint builds_card_check
  check (card is null or (card like 'data:image/webp;base64,%' and char_length(card) <= 400000));

-- Rarity names were French in the first release.
alter table public.builds drop constraint if exists builds_rarity_check;
update public.builds set rarity = case rarity when 'Suprême' then 'Supreme' when 'Éternel' then 'Eternal'
  when 'Divin' then 'Divine' when 'Transcendant' then 'Transcendent' else rarity end;
alter table public.builds add constraint builds_rarity_check check (rarity in ('Common','Uncommon','Rare','Epic',
  'Legendary','Mythic','Ancient','Celestial','Immortal','Supreme','Eternal','Divine','Cosmic','Transcendent','Ethereal'));

create index if not exists builds_recent on public.builds (created_at desc);
create index if not exists builds_ip on public.builds (ip_hash, created_at desc);

create table if not exists public.build_reports (
  build_id bigint not null references public.builds(id) on delete cascade,
  ip_hash  text not null,
  primary key (build_id, ip_hash)
);

-- No direct access: only the functions and the view below are open to the app.
alter table public.builds enable row level security;
alter table public.build_reports enable row level security;
revoke all on public.builds, public.build_reports from anon, authenticated;

-- Known stats only, each within a sane range.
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

-- Hash of the caller's address, used for rate limits. The address itself is never stored.
create or replace function public.zcd_ip_hash() returns text
language sql stable set search_path = public, extensions as $$
  select encode(digest(coalesce(split_part(
    coalesce(current_setting('request.headers', true)::json ->> 'x-forwarded-for', 'local'), ',', 1), 'local')
    || ':zcd', 'sha256'), 'hex')
$$;

drop function if exists public.publish_build(text,text,text,jsonb,text,text,text,text,text);
create or replace function public.publish_build(
  p_player text, p_weapon text, p_rarity text, p_stats jsonb, p_token text,
  p_skin text default null, p_role text default 'boss', p_note text default null, p_version text default null,
  p_card text default null)
returns bigint language plpgsql security definer set search_path = public, extensions as $$
declare ip text := zcd_ip_hash(); th text; new_id bigint;
begin
  if p_token is null or p_token !~ '^[0-9a-f]{64}$' then raise exception 'invalid_token'; end if;
  if not zcd_valid_stats(p_stats) then raise exception 'invalid_stats'; end if;
  if (select count(*) from builds where ip_hash = ip and created_at > now() - interval '1 hour') >= 5 then
    raise exception 'rate_limited';
  end if;
  th := encode(digest(p_token, 'sha256'), 'hex');
  if (select count(*) from builds where token_hash = th) >= 30 then raise exception 'build_limit'; end if;
  insert into builds (player, weapon, skin, rarity, role, stats, note, app_version, token_hash, ip_hash, card)
  values (btrim(p_player), p_weapon, nullif(btrim(p_skin), ''), p_rarity, coalesce(p_role, 'boss'), p_stats,
          nullif(btrim(p_note), ''), p_version, th, ip, p_card)
  returning id into new_id;
  return new_id;
end $$;

create or replace function public.delete_build(p_id bigint, p_token text) returns boolean
language plpgsql security definer set search_path = public, extensions as $$
begin
  delete from builds where id = p_id and token_hash = encode(digest(coalesce(p_token, ''), 'sha256'), 'hex');
  return found;
end $$;

-- Three reports from three different addresses hide a build. Reset `reports` in the table to show it again.
create or replace function public.report_build(p_id bigint) returns boolean
language plpgsql security definer set search_path = public, extensions as $$
begin
  insert into build_reports (build_id, ip_hash) values (p_id, zcd_ip_hash()) on conflict do nothing;
  if found then update builds set reports = reports + 1 where id = p_id; end if;
  return found;
end $$;

create or replace function public.build_card(p_id bigint) returns text
language sql stable security definer set search_path = public as $$
  select card from builds where id = p_id and not hidden and reports < 3
$$;

revoke all on function public.publish_build(text,text,text,jsonb,text,text,text,text,text,text) from public;
revoke all on function public.build_card(bigint) from public;
revoke all on function public.delete_build(bigint,text) from public;
revoke all on function public.report_build(bigint) from public;
grant execute on function public.publish_build(text,text,text,jsonb,text,text,text,text,text,text) to anon, authenticated;
grant execute on function public.build_card(bigint) to anon, authenticated;
grant execute on function public.delete_build(bigint,text) to anon, authenticated;
grant execute on function public.report_build(bigint) to anon, authenticated;

create or replace view public.builds_public as
  select id, created_at, player, weapon, skin, rarity, role, stats, note, app_version, card is not null as has_card
  from public.builds where not hidden and reports < 3;
grant select on public.builds_public to anon, authenticated;

-- The two builds shared on Discord on 7 December 2026.
insert into public.builds (player, weapon, skin, rarity, role, stats, note, token_hash, created_at)
select * from (values
  ('Discord', 'Barrett', 'Frostbite', 'Ethereal', 'boss',
   '{"damage":14182418,"fire_rate":1416,"magazine":43,"reload":0.32,"accuracy":87,"crit_chance":100,"crit_damage":23.26,"double_shot":256,"bounce":320,"giant_slayer":1751}'::jsonb,
   'Shared on Discord', 'seed', timestamptz '2026-12-07 22:47+01'),
  ('Discord', 'Deagle', 'Galaxy', 'Ethereal', 'boss',
   '{"damage":6369372,"fire_rate":4427,"magazine":61,"reload":0.16,"accuracy":45,"crit_chance":100,"crit_damage":23.26,"double_shot":768,"giant_slayer":1751}'::jsonb,
   'Shared on Discord', 'seed', timestamptz '2026-12-07 22:47+01')
) v where not exists (select 1 from public.builds where token_hash = 'seed');
update public.builds set note = 'Shared on Discord' where token_hash = 'seed' and note = 'Capture Discord';
