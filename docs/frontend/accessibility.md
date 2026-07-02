# Accessibility

`word-memorizer` is built to be usable with assistive technology from day one. Every interactive element has a localised `aria-label`, navigation is fully keyboard-driven, and the UI respects `prefers-reduced-motion` plus a manual high-contrast mode. This realises the a11y rules in [AGENTS.md §11](../../AGENTS.md).

## ARIA attributes

- Every interactive element (button, link, tab) carries an `aria-label` sourced from localised strings — never hardcoded text. The `Sidebar` nav items, for example, set `aria-label={t('nav.decks')}` etc.
- Radix UI primitives (`@radix-ui/react-dialog`, `react-tabs`, `react-tooltip`) provide correct ARIA roles and focus handling out of the box; the app never builds custom `div`-based controls for interactive elements.
- Live regions announce dynamic content: card reveal uses `aria-live="polite"` to surface "answer revealed"; session end uses an alert role.
- The root `AppShell` renders a skip-link `<a href="#main-content">` visible only on focus, letting keyboard users jump straight to the main content area.

```typescript
<a
    href="#main-content"
    className="sr-only focus:not-sr-only focus:absolute focus:left-2 focus:top-2 focus:z-50 focus:bg-primary focus:px-3 focus:py-1 focus:text-white"
>
    {t('common.skip')}
</a>
```

Loading states use `aria-busy="true"`; error states use `role="alert"` so screen readers announce them immediately.

## Focus management

- **Modal focus trap** — Radix Dialog traps focus inside the modal while open and restores focus to the trigger element on close. `CardEditorModal` and the onboarding wizard both rely on this.
- **Visible focus ring** — Tailwind focus utilities ensure a visible focus outline on every focusable element. The skip-link is hidden by default and revealed only on focus.
- **Route transitions** — when the route changes, focus moves to the new page's main heading so screen-reader users perceive the navigation.

## Keyboard navigation

All interactive elements are reachable via Tab and operable via Enter/Space. Application-level shortcuts live in `app/src/utils/keyboard.ts`:

| Shortcut | Action |
|----------|--------|
| `?` | Toggle the keyboard shortcut overlay (`KeyboardShortcutHint`). |
| `d` | Navigate to `/decks`. |
| `r` | Navigate to `/review`. |
| `s` | Navigate to `/stats`. |

Shortcuts are suppressed when the focus is in a text input (`isTextInput` helper) so typing into `TypedInput` or the card editor doesn't trigger navigation. The `?` overlay lists every shortcut, localised through `useLocalization`.

```typescript
export function matchesShortcut(event: KeyboardEventLike, shortcut: KeyboardShortcut): boolean;
export function isTextInput(element: EventTarget|null): boolean;
```

## High-contrast mode

`useUiStore` exposes a `highContrast` boolean. `AppShell` applies it as `data-contrast={highContrast ? 'high' : 'normal'}` on the root `<div>`. CSS variables in `globals.css` swap to a high-contrast palette when `data-contrast="high"`, respecting the `forced-colors` media query as a fallback. The `Confetti` component is suppressed entirely in high-contrast mode to avoid distracting motion (see [Animations](./animations.md)).

## Font size

`useUiStore` exposes a numeric `fontSize` (default `16`) applied as an inline `style={{fontSize: \`${fontSize}px\`}}` on the root `<div>`. Components sized with `rem` units scale relative to this base, so the `AppearanceSettings` slider rescales the entire UI without per-component overrides.

## Reduced motion

The `prefersReducedMotion` helper checks the `prefers-reduced-motion: reduce` media query; GSAP animations short-circuit when it returns `true` (see [Animations](./animations.md)). The motion utilities in `app/src/utils/motion.ts` accept an optional `timeline` parameter — when omitted, `fadeIn`/`fadeOut`/`slideIn`/`pulse` are no-ops, which is how tests and reduced-motion users bypass animation.

```typescript
export const REDUCED_MOTION_MEDIA='(prefers-reduced-motion: reduce)';
export function prefersReducedMotion(window: Window): boolean{
    return window.matchMedia(REDUCED_MOTION_MEDIA).matches;
}
```

## Testing

- Manual testing with NVDA (Windows) and VoiceOver (macOS) on the critical paths (onboarding, review session, settings).
- E2E tests via Playwright/`tauri-driver` will assert focus order and ARIA roles in a future phase (see [Testing Strategy](../testing/strategy.md)).

## Cross-links

- [Component Tree](./component-tree.md) — where a11y attributes are applied.
- [Animations](./animations.md) — reduced-motion handling.
- [i18n](../backend/i18n.md) — `aria-label` strings come from Fluent.
- [AGENTS.md §11](../../AGENTS.md) — i18n & a11y rules.
