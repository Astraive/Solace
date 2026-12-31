import { EditorSurface, type EditorSurfaceProps } from "../src/editor-surface.js";
declare const session: EditorSurfaceProps["session"];
export const unforwardedProjection = <EditorSurface session={session} projection="read-only"/>;
export const forbiddenDocumentJsx = <EditorSurface session={session}>Document text</EditorSurface>;
export const rawAttachmentCallback = <EditorSurface session={session} onReady={(attachment: object)=>{ void attachment; }}/>;
