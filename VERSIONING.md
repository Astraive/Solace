# Solace Versioning

`main` is the development branch. There are no released packages, workspace
builds, or stable compatibility promises at this stage.

Use [Semantic Versioning](https://semver.org/) once a deliverable declares a
public interface. Before publishing, identify which package APIs and adapter
versions are supported and record a version or revision for each artifact.
Rust and WASM/native binaries, the TypeScript SDK, and application images
are not assumed to be interchangeable because their version strings match.

Version persisted documents and sync protocols explicitly, independently of
package versions. A breaking format change needs documented migration or
recovery behavior and round-trip verification against representative old
data. Publish the supported reader/writer and client/server combinations
with a release that changes either format.

Call out breaking changes even before 1.0. Use the
[changelog](CHANGELOG.md) to distinguish unreleased work from published
releases. Tags, compatibility statements, and benchmark claims require
verification of their exact artifacts.
