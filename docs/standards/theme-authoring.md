# Theme authoring: neutral validated data and explicit host selection

**Status: optional S7 decision specification, not a working authoring API.**
This is the authoring and authorization companion to the
[canonical themes ownership decision](../architecture/theme-package.md).
It does not change the accepted monochrome/UI baseline, implement
`defineTheme`, create a package, authorize code execution, register a
new dependency, expose a stable SDK/MCP tool, or qualify a new platform.
The exact future typed/data implementation is tracked by the later
[THEMES-002](https://github.com/Astraive/Solace/issues/81)
and related reviewed contract work.

## One canonical neutral contract

The future pure themes boundary owns a single role vocabulary, a stock
preset registry, a versioned declarative data contract and the one
validation/normalization/resolution policy. First-party light/dark
stock design must preserve the accepted thirteen named grayscale roles
and their role/value and required-pair obligations from
[the monochrome token contract](../design/monochrome-token-contract.md).
The current UI token validator's exact accepted behavior remains in
force until a reviewed migration: exact known roles, canonical opaque
six-digit grayscale hex, deterministic refusal and frozen copy. No
custom color, token shape, or alias behavior is implied by this
ownership change alone.

Later reviewed authoring contracts may add explicitly namespaced
additional roles, neutral typography, spacing, radii, shadows, motion
and breakpoint values, aliases and inheritance. Each such family must
have an exact bounded serializable versioned representation, with
deterministic validation, units, role references, normalization and
resolution. Required standard roles cannot disappear or be shadowed by
an unreviewed custom registry. Reject missing, ambiguous, duplicate,
unsupported, conflicting or incompatible references; handle alias
cycles, excessive nesting/extent, unknown required versions, and
invalid values explicitly before presenting accepted output. Do not
guess fallback meanings or allow invalid input to partially replace
an accepted resolved snapshot. The subsequent typed/data contract
defines actual schema names, bounds, alias/override rules and result
types; the examples here describe an intended boundary, not an API
or accepted wire encoding.

Every consumer receives an immutable validated resolved role map
and its exact reviewed version/identity, not arbitrary functions,
source code or host credentials. Web code may project canonical values
to scoped CSS variables; a native host may adapt neutral values to
native presentation through an explicitly reviewed delivery and
conversion path. Neither projection creates a second registry or a
new independent inheritance engine. The pure resolver accepts only
explicit data inputs and never reads system/browser/global/tenant
preferences, filesystem, network, or application/editor state.
Local system preference discovery belongs to the appropriate host
or presentation wrapper.

## Two authoring paths, same data validation

| Path | Inputs and execution | Result and authority |
| --- | --- | --- |
| Trusted build-time developer-authored TypeScript | The developer explicitly selects reviewed source and build dependencies. A later typed `defineTheme` interface can provide literal-key/type checking and developer tooling during that authorized project build. Only trusted project code is executed in that environment. | Project a finite declarative data result; serializability, exact schema/version, role validation and deterministic resolution go through the same pure validator as JSON. Typechecking alone never admits an invalid value or grants selection rights. |
| Untrusted serializable human or agent authored data | Accept bounded neutral text/data in the approved grammar through the ordinary explicit host proposal path. No evaluation of uploaded TypeScript, JavaScript, CSS, HTML, scripts, dynamic imports, token expressions, executable plug-ins or arbitrary URL/resource loaders. No function/accessor-based theme value or host callback encoded as data. | Validate exact version, identity, shape, roles, references, values, extent and resolution with the same policy. Invalid data produces an explicit bounded refusal, not a dynamic code path, implicit fallback, or mutation. |

Trusted source means source deliberately admitted into the developer's
build, not a self-asserted `firstParty` or `trusted` field in a data
record. An untrusted attachment, MCP payload or JSON string cannot
switch to the executable authoring path. Preserve exact source/data
identities and reviewed configuration when qualifying future artifacts.
Compiled developer output is still data subject to the validator; it
must not smuggle executable values, storage keys, credentials,
document data, host references, remote resource policy or implicit
side effects across the boundary.

For example, a future developer tool may express an extended host
preset with typed literals and project that to declarative data
containing a reviewed schema identity, preset ID, optional approved
base-preset reference and bounded role values. A human theme form
or an approved agent action may propose that same data record. These
are conceptual fields only; no exact schema parser, method names,
URI scheme, mutable JavaScript interface or installable package is
specified here. The pure resolver must produce the same canonical
result from equivalent validated data regardless of how the author
created it. It cannot use actor identity to reinterpret token values.

## Explicit host-owned selection and authorization

Authoring/validation is not permission to install or activate a
preset. A later host-owned theme selection contract must separate
a proposed data change, validation/preview, explicit selection,
and a confirmed accepted presentation preference. Both a person
using UI controls and an agent through an approved host integration
must use the same bounded versioned data/proposal boundary, not
separate authority or hidden setters.

1. The caller supplies an explicit intended presentation scope,
   the proposed data/preset identity and compatible version,
   and the held preference/context identity where relevant.
   Do not infer document selection or workspace-wide authority.
2. The host validates the neutral data using the canonical
   pure validation/resolution policy. A proposed preview is
   read-only/local until the host accepts it; it may not modify
   another scope, the user document, or stored preference implicitly.
3. The actual host checks caller scope, relevant permission,
   consent, current preference version and availability. Agent
   proposals require the same human-configured opt-in policy and
   applicable confirmations as the host command; a role in a
   theme payload is not a credential or privilege grant. An
   agent-readable capability declaration, if later admitted,
   describes the same data shapes and refusal terms, not a
   separate powerful mutation API.
4. Only a committed host selection may replace the resolved
   immutable presentation values in that owner's intended scope.
   Preserve the prior accepted selection on validation/authorization
   refusal, missing required policy, stale context or incompatible
   schema. Do not silently retry or overwrite concurrent user
   preference. Persistence and cross-device sync, if later
   supported, remain explicit host-owned capabilities distinct
   from the pure resolver and document transactions.

This describes the future shared command/data boundary. No actual
command, MCP server/tool, storage synchronization, workspace ownership,
tenant policy, engine schema, or remote read/write authority is
implemented or implied. The current accepted provider remains controlled
by the caller and limited to light/dark/system, not an installed theme
marketplace or custom runtime registry.

## First-party design and opt-in customization

Solace-authored stock chrome remains monochrome, including hover,
pressed, selection, error, success and destructive states. Use explicit
non-color indicators and readable labels/accessible semantics,
not color alone. Keep the exact accepted contrast pair requirements,
in-system forced-color adaptation, visible focus, reduced-motion
obligations and user-authored document/media colors independent.
Normal theme arithmetic is not broad platform accessibility proof;
the actual platform wrapper must verify rendering, state meanings,
focus and input semantics. The Vercel UI SDK remains behind appropriate
web presentation wrappers, not inside pure authoring or validation.
No physical assistive-technology, desktop or mobile support follows
from a data-only package.

The host may deliberately opt into a compatible user or developer
presentation customization under a separately approved data contract
and explicit owner choice. Existing grayscale-only validation does
not silently admit chromatic stock or custom values. Any future
expanded role/color family must have a reviewed validation contract
and actual contrast/non-color/system-setting qualification. Preview
custom data in the intended scoped host before activation. Never
use a user document's content colors, workspace object values,
or an agent's suggestion to decide global chrome by default.
Keep the accepted first-party default available without new external runtime
dependencies, account or service.

## Review controls for the later implementation

This is a specification-level control table, not observed parser,
browser, TypeScript or publication output. These cases provide
unambiguous future acceptance direction and failure behavior.

| Case | Required decision |
| --- | --- |
| Reviewed trusted TypeScript projects equivalent approved data as a human/agent proposal | The same canonical validator and resolver must produce equal immutable semantic values; host activation still requires the same selection policy. |
| Required role missing, malformed value, cyclic/unknown alias, conflicting preset/unsupported version | Explicit finite refusal; prior accepted resolved data and host choice unchanged. No inferred fallback or partial activation. |
| Uploaded TypeScript, embedded function/HTML/CSS/URL expression, or payload claiming `trusted` | Data-only path refuses unsupported executable/resource-bearing shape. No evaluator or implicit loader. |
| Agent submits correct data without applicable host authorization, or a stale preference context | No activation or persistence; distinct host refusal. The pure validator's success is not permission. |
| UI adds its own independent theme inheritance/preset registry | **Hold**: violates canonical ownership. Use the pure resolved values and scoped projections instead. |
| Native host imports web components to consume token values, or a pure resolver imports React/UI | Hold reverse or framework dependency; use a separately qualified data artifact and host conversion. |
| Stock first-party chrome becomes chromatic accidentally or loses focus/selection semantics | Hold the stock proof; preserve accepted role values, system adaptation and non-color state cues. |

The [architecture amendment map](../architecture/theme-package.md)
retains historical UI-001–004 and UI-015 ownership/evidence and keeps
later layouts work separate. A future implementation must supply exact
source/version and target-specific fixtures, direct dependency audit,
positive/negative data and typed authoring tests, actual neutral pack
and consumer checks and appropriate rendered target evidence. The
decision here is complete only as reviewed architecture; package and
release gates remain unqualified.
