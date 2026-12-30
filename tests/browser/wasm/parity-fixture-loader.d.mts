// Private verification-only artifact; not a public product bridge API.
export type FixtureRun =
  | {readonly kind:"observed";readonly bytes:number;readonly sha256:string;readonly text:string}
  | {readonly kind:"refused";readonly code:string};
export function runSealedParityFixture(options: unknown): Promise<FixtureRun>;
