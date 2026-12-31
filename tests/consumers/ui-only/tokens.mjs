import * as data from "solace-ui/tokens";
const rejected = {...data.SEMANTIC_THEMES.light};
delete rejected["selection-mark"];
const observation = {
  runtimeExports: Object.keys(data).sort(),
  roles: [...data.SEMANTIC_TOKEN_ROLES],
  themes: data.SEMANTIC_THEMES,
  frozen: [data.SEMANTIC_TOKEN_ROLES, data.SEMANTIC_THEMES, data.SEMANTIC_THEMES.light,
    data.SEMANTIC_THEMES.dark].every(Object.isFrozen),
  rejected: data.validateSemanticTokens(rejected),
  retained: Object.hasOwn(data.SEMANTIC_THEMES.light, "selection-mark")
};
globalThis.localTokenObservation = observation;
if (typeof window === "undefined") console.log(JSON.stringify(observation));
