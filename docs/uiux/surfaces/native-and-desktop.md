# Desktop and native host experience

Shared editor semantics do not make one surface a valid proxy for
another. Follow the [toolchain/target inventory](../../guides/toolchain-matrix.md)
and [architecture dependency boundaries](../../architecture/decisions/workspace-boundaries.md).
This handbook does not choose OS versions, devices, WebViews or a native
binding/renderer before the applicable decision.

## Desktop and WebView

Design for actual window resizing, app chrome and keyboard-driven use.
Let a narrow window remain functional; allow the document to use the
space available while navigation and detail panels may collapse or be
reached through an existing action. Respect platform shortcut, context
menu and focus conventions. Avoid hiding an active target behind sticky
or installed-window chrome.

A web-browser check does not qualify Tauri. Test the actual approved
OS/WebView, input methods, clipboard, drag behavior, native menus,
keyboard shortcuts and resizing for that target where applicable. Use
verified semantic token mapping; do not claim native integration from a
browser mock.

## Native editing surfaces

- Preserve native editor/input behavior, accessibility, gesture/keyboard
  affordances and platform text sizing. The native shell may use
  approved shared semantic data, but it does not import DOM components
  or depend on browser-specific UI behavior.
- Place persistent controls within the actual safe areas and account for
  the physical/software keyboard, status/system navigation bars,
  orientation and scrolling. Check that focused inputs and document
  selection remain visible after a keyboard or panel change.
- Use generous platform-appropriate actionable hit areas independent
  of the glyph size. As provisional design targets, aim for at least
  44 pt on iOS and 48 dp on Android, then verify the actual platform and
  accessibility requirements for the supported scope. These are not a
  shared web dimension, blanket component setting or new support claim.
- Prefer platform-native controls where suitable. Provide appropriate
  roles, names, state, focus, accessible gestures and alternatives to
  dragging or swiping. Do not compete with system back or navigation
  gestures.
- Work with the actual system text size, high-contrast, reduced-motion,
  keyboard, RTL and screen-reader configuration. Test reflow rather
  than forcing text sizes and positions to match a mock.
- If native projection of a stock glyph is not approved or available,
  retain a clearly named native text action. Do not import an external
  icon package to make the native screen look like the web version.

## Separate evidence

Phone-sized desktop browser checks establish responsive web layout only.
Browser tools can simulate some events, but simulated touch is not
physical-device proof; iOS and Android simulator runs are likewise
supplementary. Verify actual release-mode native artifacts on declared
devices, OS and configuration for each required physical-device
observation. Record device model/class without private identifiers.

The mobile interaction and safe-area lessons are informed by UI UX Pro
Max and Emil Kowalski's skills; the applicable
[reference index](../references/upstream-index.md) documents the inspected
sources. Existing Solace contracts and actual platform requirements win.
