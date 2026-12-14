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
-- Screenshot of the weapon card, stored with the build as a small WebP data URL (about 300 KB at most),
-- or JPEG from browsers that can't write WebP (Safari on iPhone).
alter table public.builds add column if not exists card text;
alter table public.builds drop constraint if exists builds_card_check;
alter table public.builds add constraint builds_card_check
  check (card is null or ((card like 'data:image/webp;base64,%' or card like 'data:image/jpeg;base64,%') and char_length(card) <= 400000));

-- Cores fitted on the weapon: [{"key": "combo", "tier": 8}, ...], one per attachment at most.
alter table public.builds add column if not exists cores jsonb not null default '[]';
create or replace function public.zcd_valid_cores(c jsonb) returns boolean
language sql immutable set search_path = public as $$
  select jsonb_typeof(c) = 'array' and jsonb_array_length(c) <= 7 and not exists (
    select 1 from jsonb_array_elements(c) e
    where jsonb_typeof(e) <> 'object'
       or not (e ->> 'key' = any (array['burn','drop_chance','vitality','poison','speed_on_kill','long_range','luck','frost',
              'lifesteal_on_kill','ammo_saver','close_combat','explosion_on_death','execute','better_roll','combo','dodge']))
       or jsonb_typeof(e -> 'tier') <> 'number' or (e ->> 'tier')::int not between 1 and 8)
$$;
alter table public.builds drop constraint if exists builds_cores_check;
alter table public.builds add constraint builds_cores_check check (zcd_valid_cores(cores));

-- Rarity names were French in the first release.
alter table public.builds drop constraint if exists builds_rarity_check;
update public.builds set rarity = case rarity when 'Suprême' then 'Supreme' when 'Éternel' then 'Eternal'
  when 'Divin' then 'Divine' when 'Transcendant' then 'Transcendent' else rarity end;
alter table public.builds add constraint builds_rarity_check check (rarity in ('Common','Uncommon','Rare','Epic',
  'Legendary','Mythic','Ancient','Celestial','Immortal','Supreme','Eternal','Divine','Cosmic','Transcendent','Ethereal','Primordial','Sacred'));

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
drop function if exists public.publish_build(text,text,text,jsonb,text,text,text,text,text,text);
drop function if exists public.publish_build(text,text,text,jsonb,text,text,text,text,text,text,text);
-- p_admin_key lets the owner enter a whole clan without hitting the limits.
create or replace function public.publish_build(
  p_player text, p_weapon text, p_rarity text, p_stats jsonb, p_token text,
  p_skin text default null, p_role text default 'boss', p_note text default null, p_version text default null,
  p_card text default null, p_admin_key text default null, p_cores jsonb default '[]')
returns bigint language plpgsql security definer set search_path = public, extensions as $$
declare ip text := zcd_ip_hash(); th text; new_id bigint;
begin
  if p_token is null or p_token !~ '^[0-9a-f]{64}$' then raise exception 'invalid_token'; end if;
  if not zcd_valid_stats(p_stats) then raise exception 'invalid_stats'; end if;
  if not zcd_valid_cores(coalesce(p_cores, '[]')) then raise exception 'invalid_stats'; end if;
  th := encode(digest(p_token, 'sha256'), 'hex');
  if not zcd_is_admin(p_admin_key) then
    if (select count(*) from builds where ip_hash = ip and created_at > now() - interval '1 hour') >= 20 then
      raise exception 'rate_limited';
    end if;
    if (select count(*) from builds where token_hash = th) >= 100 then raise exception 'build_limit'; end if;
  end if;
  insert into builds (player, weapon, skin, rarity, role, stats, note, app_version, token_hash, ip_hash, card, cores)
  values (btrim(p_player), p_weapon, nullif(btrim(p_skin), ''), p_rarity, coalesce(p_role, 'boss'), p_stats,
          nullif(btrim(p_note), ''), p_version, th, ip, p_card, coalesce(p_cores, '[]'))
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

revoke all on function public.publish_build(text,text,text,jsonb,text,text,text,text,text,text,text,jsonb) from public;
revoke all on function public.build_card(bigint) from public;
revoke all on function public.delete_build(bigint,text) from public;
revoke all on function public.report_build(bigint) from public;
grant execute on function public.publish_build(text,text,text,jsonb,text,text,text,text,text,text,text,jsonb) to anon, authenticated;
grant execute on function public.build_card(bigint) to anon, authenticated;
grant execute on function public.delete_build(bigint,text) to anon, authenticated;
grant execute on function public.report_build(bigint) to anon, authenticated;

create or replace view public.builds_public as
  select id, created_at, player, weapon, skin, rarity, role, stats, note, app_version, card is not null as has_card, cores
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

-- Moderation. The admin key is a long random secret kept in the owner's app; only its SHA-256 hash is stored here.
-- Add one with: insert into public.zcd_admins (key_hash) values (encode(extensions.digest('<key>', 'sha256'), 'hex'));
create table if not exists public.zcd_admins (
  key_hash   text primary key check (key_hash ~ '^[0-9a-f]{64}$'),
  created_at timestamptz not null default now()
);
alter table public.zcd_admins enable row level security;
revoke all on public.zcd_admins from anon, authenticated;

create or replace function public.zcd_is_admin(p_key text) returns boolean
language sql stable security definer set search_path = public, extensions as $$
  select coalesce(char_length(p_key) >= 32, false)
     and exists (select 1 from zcd_admins where key_hash = encode(digest(p_key, 'sha256'), 'hex'))
$$;

create or replace function public.admin_check(p_key text) returns boolean
language sql stable security definer set search_path = public as $$ select zcd_is_admin(p_key) $$;

-- Every build, hidden or reported ones included (never tokens, addresses or screenshots).
create or replace function public.admin_list(p_key text) returns jsonb
language plpgsql stable security definer set search_path = public as $$
begin
  if not zcd_is_admin(p_key) then raise exception 'not_admin'; end if;
  return coalesce((select jsonb_agg(jsonb_build_object('id', id, 'created_at', created_at, 'player', player, 'weapon', weapon,
    'skin', skin, 'rarity', rarity, 'role', role, 'stats', stats, 'note', note, 'app_version', app_version,
    'has_card', card is not null, 'cores', cores, 'reports', reports, 'hidden', hidden or reports >= 3) order by created_at desc) from builds), '[]');
end $$;

create or replace function public.admin_delete(p_id bigint, p_key text) returns boolean
language plpgsql security definer set search_path = public as $$
begin
  if not zcd_is_admin(p_key) then raise exception 'not_admin'; end if;
  delete from builds where id = p_id;
  return found;
end $$;

-- Hiding keeps the build; showing it again also clears its reports.
create or replace function public.admin_set_hidden(p_id bigint, p_hidden boolean, p_key text) returns boolean
language plpgsql security definer set search_path = public as $$
begin
  if not zcd_is_admin(p_key) then raise exception 'not_admin'; end if;
  update builds set hidden = p_hidden, reports = case when p_hidden then reports else 0 end where id = p_id;
  if not found then return false; end if;
  if not p_hidden then delete from build_reports where build_id = p_id; end if;
  return true;
end $$;

create or replace function public.admin_set_card(p_id bigint, p_card text, p_key text) returns boolean
language plpgsql security definer set search_path = public as $$
begin
  if not zcd_is_admin(p_key) then raise exception 'not_admin'; end if;
  update builds set card = p_card where id = p_id;
  return found;
end $$;

-- The admin can open screenshots of hidden builds too.
create or replace function public.admin_card(p_id bigint, p_key text) returns text
language plpgsql stable security definer set search_path = public as $$
begin
  if not zcd_is_admin(p_key) then raise exception 'not_admin'; end if;
  return (select card from builds where id = p_id);
end $$;

revoke all on function public.zcd_is_admin(text) from public, anon, authenticated;
revoke all on function public.admin_check(text), public.admin_list(text), public.admin_delete(bigint,text),
  public.admin_set_hidden(bigint,boolean,text), public.admin_set_card(bigint,text,text), public.admin_card(bigint,text) from public;
grant execute on function public.admin_check(text), public.admin_list(text), public.admin_delete(bigint,text),
  public.admin_set_hidden(bigint,boolean,text), public.admin_set_card(bigint,text,text), public.admin_card(bigint,text)
  to anon, authenticated;

-- Feedback from players: bugs, ideas, opinions. Same rules as the builds: no direct access to the table,
-- anyone can send through send_feedback (with limits), only the admin key can read.
create table if not exists public.feedback (
  id          bigint generated always as identity primary key,
  created_at  timestamptz not null default now(),
  kind        text not null check (kind in ('bug', 'idea', 'other')),
  rating      smallint check (rating between 1 and 5),
  message     text not null check (char_length(message) between 3 and 1500),
  contact     text check (char_length(contact) <= 100),
  platform    text check (platform in ('web', 'windows')),
  app_version text check (char_length(app_version) <= 40),
  lang        text check (lang in ('en', 'fr')),
  ip_hash     text not null,
  done        boolean not null default false
);
create index if not exists feedback_ip on public.feedback (ip_hash, created_at desc);
alter table public.feedback enable row level security;
revoke all on public.feedback from anon, authenticated;

create or replace function public.send_feedback(
  p_kind text, p_message text, p_rating int default null, p_contact text default null,
  p_platform text default null, p_version text default null, p_lang text default null)
returns boolean language plpgsql security definer set search_path = public, extensions as $$
declare ip text := zcd_ip_hash();
begin
  if (select count(*) from feedback where ip_hash = ip and created_at > now() - interval '1 hour') >= 5
     or (select count(*) from feedback where ip_hash = ip and created_at > now() - interval '1 day') >= 20 then
    raise exception 'rate_limited';
  end if;
  insert into feedback (kind, rating, message, contact, platform, app_version, lang, ip_hash)
  values (p_kind, p_rating, btrim(p_message), nullif(btrim(p_contact), ''), p_platform, p_version, p_lang, ip);
  return true;
exception when check_violation or not_null_violation then
  raise exception 'invalid_feedback';
end $$;

create or replace function public.admin_feedback(p_key text) returns jsonb
language plpgsql stable security definer set search_path = public as $$
begin
  if not zcd_is_admin(p_key) then raise exception 'not_admin'; end if;
  return coalesce((select jsonb_agg(jsonb_build_object('id', id, 'created_at', created_at, 'kind', kind, 'rating', rating,
    'message', message, 'contact', contact, 'platform', platform, 'app_version', app_version, 'lang', lang, 'done', done)
    order by created_at desc) from (select * from feedback order by created_at desc limit 500) f), '[]');
end $$;

create or replace function public.admin_feedback_done(p_id bigint, p_done boolean, p_key text) returns boolean
language plpgsql security definer set search_path = public as $$
begin
  if not zcd_is_admin(p_key) then raise exception 'not_admin'; end if;
  update feedback set done = p_done where id = p_id;
  return found;
end $$;

create or replace function public.admin_feedback_delete(p_id bigint, p_key text) returns boolean
language plpgsql security definer set search_path = public as $$
begin
  if not zcd_is_admin(p_key) then raise exception 'not_admin'; end if;
  delete from feedback where id = p_id;
  return found;
end $$;

revoke all on function public.send_feedback(text,text,int,text,text,text,text), public.admin_feedback(text),
  public.admin_feedback_done(bigint,boolean,text), public.admin_feedback_delete(bigint,text) from public;
grant execute on function public.send_feedback(text,text,int,text,text,text,text), public.admin_feedback(text),
  public.admin_feedback_done(bigint,boolean,text), public.admin_feedback_delete(bigint,text) to anon, authenticated;
