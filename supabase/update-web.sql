-- Update for the web version (December 2026): iPhone screenshots and player feedback. Safe to run more than once.

alter table public.builds drop constraint if exists builds_card_check;
alter table public.builds add constraint builds_card_check
  check (card is null or ((card like 'data:image/webp;base64,%' or card like 'data:image/jpeg;base64,%') and char_length(card) <= 400000));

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
