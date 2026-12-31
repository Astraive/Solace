// Compile-only actual unresolved/externalized authority edge; never execute.
import { openSession } from "solace-sdk";
export const forbidden = openSession;
