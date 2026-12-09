-- Lets builds published from an iPhone keep their screenshot (Safari saves JPEG, not WebP).
alter table public.builds drop constraint if exists builds_card_check;
alter table public.builds add constraint builds_card_check
  check (card is null or ((card like 'data:image/webp;base64,%' or card like 'data:image/jpeg;base64,%') and char_length(card) <= 400000));
