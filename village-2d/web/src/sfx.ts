/** Tiny synthesized taps. No samples, so the cold load stays small. */

let ctx: AudioContext | null = null;
let muted = false;

export function setMuted(on: boolean): void {
  muted = on;
  try {
    localStorage.setItem("stonehaven-2d-mute", on ? "1" : "0");
  } catch {
    /* private mode */
  }
}

export function mutedNow(): boolean {
  return muted;
}

export function loadMute(): boolean {
  try {
    muted = localStorage.getItem("stonehaven-2d-mute") === "1";
  } catch {
    muted = false;
  }
  return muted;
}

function tone(freq: number, dur: number, type: OscillatorType, gain = 0.06): void {
  if (muted) return;
  const AC = window.AudioContext || (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
  if (!AC) return;
  ctx = ctx ?? new AC();
  if (ctx.state === "suspended") void ctx.resume();
  const o = ctx.createOscillator();
  const g = ctx.createGain();
  o.type = type;
  o.frequency.value = freq;
  g.gain.setValueAtTime(gain, ctx.currentTime);
  g.gain.exponentialRampToValueAtTime(0.001, ctx.currentTime + dur);
  o.connect(g);
  g.connect(ctx.destination);
  o.start();
  o.stop(ctx.currentTime + dur);
}

export const sfx = {
  tap: () => tone(720, 0.05, "square", 0.04),
  collect: () => {
    tone(880, 0.08, "sine", 0.07);
    tone(1320, 0.12, "sine", 0.04);
  },
  place: () => tone(240, 0.09, "triangle", 0.08),
  upgrade: () => tone(520, 0.14, "sawtooth", 0.04),
  sword: () => tone(180, 0.06, "square", 0.05),
  arrow: () => tone(1400, 0.04, "square", 0.03),
  cannon: () => tone(90, 0.16, "sawtooth", 0.07),
};
