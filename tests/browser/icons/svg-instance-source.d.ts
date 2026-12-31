// Fixture-only text loader declaration for exact selected admitted SVG files.
declare module "*.svg" {
  const source: string;
  export default source;
}
