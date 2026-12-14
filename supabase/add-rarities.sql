-- Run once in the Supabase SQL editor: lets builds use the Primordial and Sacred rarities.
alter table public.builds drop constraint if exists builds_rarity_check;
alter table public.builds add constraint builds_rarity_check check (rarity in ('Common','Uncommon','Rare','Epic',
  'Legendary','Mythic','Ancient','Celestial','Immortal','Supreme','Eternal','Divine','Cosmic','Transcendent','Ethereal','Primordial','Sacred'));
