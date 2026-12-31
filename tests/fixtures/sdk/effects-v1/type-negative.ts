import type { TelemetryEffect, EffectToken, EffectLane } from "solace-sdk";
declare const telemetry: TelemetryEffect;
declare const token: EffectToken;
void telemetry.projection;
token.cancelled = false;
const lane: EffectLane = "renderer";
void lane;
