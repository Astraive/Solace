import { SEMANTIC_THEMES, SEMANTIC_TOKEN_ROLES, validateSemanticTokens,
         type SemanticThemeTokens, type SemanticTokenRole } from "solace-ui/tokens";
const tokens: SemanticThemeTokens = SEMANTIC_THEMES.dark;
const role: SemanticTokenRole = SEMANTIC_TOKEN_ROLES[0];
export const observed = {value:tokens[role],probe:validateSemanticTokens(tokens)};
