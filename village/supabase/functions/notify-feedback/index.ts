// Stonehaven: Telegram alerts for in-game feedback (notify.ts has the logic and the modes).
// Deploy with --no-verify-jwt: the database calls it with the shared secret header instead
// (014_feedback.sql, feedback_ping). FEEDBACK-LAUNCH.md has the order and the checks.
import { createClient } from "npm:@supabase/supabase-js@2";
import { handle, type Row, type Store } from "./notify.ts";

const COLS = "id, kind, text, meta, at, notified_at";

Deno.serve((req) => {
  const admin = createClient(Deno.env.get("SUPABASE_URL")!, Deno.env.get("SUPABASE_SERVICE_ROLE_KEY")!, {
    auth: { persistSession: false },
  });
  const store: Store = {
    async get(id) {
      const { data } = await admin.from("bug_reports").select(COLS).eq("id", id).maybeSingle();
      return (data as Row | null) ?? null;
    },
    async unsent(since) {
      const { data } = await admin.from("bug_reports").select(COLS).is("notified_at", null).gte("at", since)
        .order("id", { ascending: true }).limit(200);
      return (data as Row[] | null) ?? [];
    },
    async mark(ids) {
      if (ids.length) await admin.from("bug_reports").update({ notified_at: new Date().toISOString() }).in("id", ids);
    },
  };
  return handle(req, { env: (k) => Deno.env.get(k), fetch, store, now: Date.now, log: (m) => console.log(m) });
});
