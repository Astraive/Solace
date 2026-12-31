import { attachHostEffects, type ChangeStream, type EffectToken, type DocumentEffect,
  type TelemetryEffect, type EffectLane, type EffectSettlement, type HostEffectOptions, type HostEffects } from "solace-sdk";
declare const stream: ChangeStream;
const pending: (() => void)[] = [];
const lane: EffectLane = "index";
const options: HostEffectOptions = {
  schedule(task) { pending.push(task); },
  persistence(effect: DocumentEffect) { const token: EffectToken = effect.token; void effect.projection; void token.cancelled; },
  index(effect) { if (effect.token.cancelled) return; void effect.token.context.revision; },
  telemetry(effect: TelemetryEffect) { void effect.token.latestAcceptedContext; },
  onSettled(result: EffectSettlement) { void [result.lane, result.status, result.context, lane]; }
};
const observer: HostEffects = attachHostEffects(stream, options);
void observer.latestAcceptedContext;
observer.dispose();
