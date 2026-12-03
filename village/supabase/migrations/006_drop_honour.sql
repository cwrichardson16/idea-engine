-- Drops the honour button (log_reviews): Conner removed self-reported reviews.
-- Applied live 2026-11-28 as migration "drop_honour"; this file records it.
drop function public.log_reviews(int, int);
