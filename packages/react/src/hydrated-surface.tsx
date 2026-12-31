import { useEffect, useState } from "react";
import type { BindingCommandReply, CommandBatch, CompactDeliveryV1, EditingSession, ProjectionSnapshot } from "solace-sdk";
import { EditorSurface } from "./editor-surface.js";

/** A caller-owned checked session. This package never selects or starts an engine. */
export type HydrationSession = EditingSession<CommandBatch, BindingCommandReply, ProjectionSnapshot, CompactDeliveryV1>;
export type HydrationBinding =
  | Readonly<{ kind: "pending" | "missing-binding" | "incompatible-binding" }>
  | Readonly<{ kind: "ready"; session: HydrationSession }>;
export type HydrationMountErrorCode =
  | "invalid-root" | "root-in-use" | "session-in-use" | "baseline-refused" | "detached" | "mount-failed";
export type HydratedEditorSurfaceProps = Readonly<{
  binding?: HydrationBinding;
  editable?: boolean;
  label?: string;
  onReady?: () => void;
  onMountError?: (code: HydrationMountErrorCode) => void;
}>;

type Status = "waiting" | "missing-binding" | "incompatible-binding" | "mount-failed";
function StatusMessage({ status, code }: { status: Status; code?: HydrationMountErrorCode }) {
  const text = status === "waiting" ? "Preparing editor."
    : status === "missing-binding" ? "Editor unavailable: no engine binding."
    : status === "incompatible-binding" ? "Editor unavailable: incompatible engine binding."
    : "Editor unavailable: attachment failed.";
  return <div data-solace-react-status={status} role="status" aria-disabled="true"
    aria-busy={status === "waiting" ? "true" : undefined} data-solace-mount-error={code}>{text}</div>;
}

/**
 * The server and first hydration render have the same inert placeholder.
 * Only after the client commits may the existing owned lifecycle mount.
 * The host supplies a checked session or an explicit availability state.
 * Removing this component never closes the host's session.
 */
export function HydratedEditorSurface({ binding, editable = false, label, onReady, onMountError }: HydratedEditorSurfaceProps) {
  const [hydrated, setHydrated] = useState(false);
  const [failure, setFailure] = useState<Readonly<{ session: HydrationSession; code: HydrationMountErrorCode }> | null>(null);
  useEffect(() => { setHydrated(true); }, []);
  // In particular, do not even inspect a candidate session on the server.
  if (!hydrated || binding?.kind === "pending") return <StatusMessage status="waiting" />;
  if (!binding || binding.kind === "missing-binding") return <StatusMessage status="missing-binding" />;
  if (binding.kind !== "ready" || !binding.session || binding.session.state === "disposed" || binding.session.state === "disposing")
    return <StatusMessage status="incompatible-binding" />;
  const session = binding.session;
  if (failure?.session === session) return <StatusMessage status="mount-failed" code={failure.code} />;
  return <EditorSurface session={session} editable={editable} label={label} onReady={onReady}
    onMountError={code => { setFailure({ session, code }); onMountError?.(code); }} />;
}
