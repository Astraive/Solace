import { HydratedEditorSurface, type HydratedEditorSurfaceProps, type HydrationBinding, type HydrationSession } from "solace-react";
import type { CommandBatch, BindingCommandReply, CompactDeliveryV1, EditingSession, ProjectionSnapshot } from "solace-sdk";
declare const realSession: EditingSession<CommandBatch, BindingCommandReply, ProjectionSnapshot, CompactDeliveryV1>;
const session: HydrationSession = realSession;
const binding: HydrationBinding = { kind: "ready", session };
const props: HydratedEditorSurfaceProps = { binding, label:"Actual admitted document", editable:false, onReady:() => {}, onMountError: code => { const finite:string = code; void finite; } };
export const valid = <HydratedEditorSurface {...props} />;
export const absent = <HydratedEditorSurface binding={{kind:"missing-binding"}} />;
