// Stonehaven: the end of a PvP raid, replayed on the server (engine.ts).
//  POST {raid, result} with the player's bearer token → finish_raid's answer
//  ({ok, raid, stars, percent, gold, grain, trophies, defender_trophies,
//  shield_h, destroyed, flags} | {ok: true, void: true} | {ok: false, reason}).
// The attacker is the token's user; the database calls use the service role
// (raid_referee_input / finish_raid_referee are service role only, 013).
import { createClient } from "npm:@supabase/supabase-js@2";
import { check, type Json, loadReferee, parseBody } from "./engine.ts";

const CORS = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Headers": "authorization, apikey, content-type, x-client-info",
  "Access-Control-Allow-Methods": "POST, OPTIONS",
};
function json(body: unknown, status = 200) {
  return new Response(JSON.stringify(body), { status, headers: { ...CORS, "Content-Type": "application/json" } });
}

const replay = loadReferee();

Deno.serve(async (req) => {
  if (req.method === "OPTIONS") return new Response("ok", { headers: CORS });
  if (req.method !== "POST") return json({ error: "POST only" }, 405);
  const admin = createClient(Deno.env.get("SUPABASE_URL")!, Deno.env.get("SUPABASE_SERVICE_ROLE_KEY")!, {
    auth: { persistSession: false },
  });
  const token = (req.headers.get("authorization") ?? "").replace(/^Bearer\s+/i, "");
  if (!token) return json({ error: "sign in" }, 401);
  const { data: who, error: authError } = await admin.auth.getUser(token);
  if (authError || !who?.user) return json({ error: "sign in" }, 401);
  const body = parseBody(await req.text());
  if (!body) return json({ error: "bad request" }, 400);
  const rpc = async (fn: string, args: Json): Promise<Json> => {
    const { data, error } = await admin.rpc(fn, args);
    if (error) throw new Error(error.message);
    return data as Json;
  };
  try {
    const out = await check(
      {
        input: (raid, attacker, result) => rpc("raid_referee_input", { p_raid: raid, p_attacker: attacker, p_result: result }),
        finish: (raid, attacker, result, verdict) =>
          rpc("finish_raid_referee", { p_raid: raid, p_attacker: attacker, p_result: result, p_ref: verdict }),
        replay,
      },
      who.user.id,
      body.raid,
      body.result,
    );
    return json(out);
  } catch (e) {
    const why = String((e as Error)?.message ?? e);
    // "no such raid" is final for this request; anything else is worth a retry.
    return json({ error: why.includes("no such raid") ? "no such raid" : "try again" }, why.includes("no such raid") ? 404 : 503);
  }
});
