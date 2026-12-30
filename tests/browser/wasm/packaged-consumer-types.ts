// Typecheck from the external installed package, not source aliases.
import { initializeExchange } from "solace-wasm-local-fixture";
import type { ExchangeBinding, ExchangeInitialization, ExchangeInitializationOptions } from "solace-wasm-local-fixture";

const init: (options: ExchangeInitializationOptions) => Promise<ExchangeInitialization> = initializeExchange;
type ReadContext = ReturnType<ExchangeBinding["readContext"]>;
export type { ReadContext };
export { init };
