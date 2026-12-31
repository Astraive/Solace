import { HydratedEditorSurface } from "solace-react";
const bad = <HydratedEditorSurface binding={{kind:"ready"}} />;
const unsupported = <HydratedEditorSurface binding={{kind:"other"}} />;
const factory = <HydratedEditorSurface factory={() => null} />;
const children = <HydratedEditorSurface>not a document</HydratedEditorSurface>;
void [bad,unsupported,factory,children];
