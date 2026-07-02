# Animations

`word-memorizer` uses GSAP for declarative, reduced-motion-aware animations. The motion utilities live in `app/src/utils/motion.ts`; canvas-based effects like the level-up `Confetti` are standalone components. Every animation short-circuits when the user has `prefers-reduced-motion: reduce` enabled or when running in high-contrast mode (see [Accessibility](./accessibility.md)).

## Motion utilities (`utils/motion.ts`)

The motion module exposes four primitives plus the `prefersReducedMotion` helper. Each primitive accepts an optional `timeline` (the `gsap` module) — when omitted the function is a no-op, which is how tests and reduced-motion users bypass animation without conditional branches at call sites.

```typescript
export type Easing='power1'|'power2'|'power3'|'power4'|'back'|'elastic'|'bounce'|'none';
export interface MotionOptions{
    duration?: number;
    delay?: number;
    ease?: Easing;
    repeat?: number;
    yoyo?: boolean;
}
export async function fadeIn(target: Element, options: FadeOptions={}, timeline?: typeof gsap): Promise<void>;
export async function fadeOut(target: Element, options: FadeOptions={}, timeline?: typeof gsap): Promise<void>;
export async function slideIn(target: Element, options: SlideOptions={}, timeline?: typeof gsap): Promise<void>;
export async function pulse(target: Element, timeline?: typeof gsap): Promise<void>;
```

### `fadeIn` / `fadeOut`

Opacity tween with sensible defaults (`duration=0.3`, `power2.out`/`power2.in`). Used for card reveal, modal transitions, and empty-state placeholders.

### `slideIn`

Combined opacity + translate tween. `direction` (`up`/`down`/`left`/`right`) selects the axis and sign of the offset; `distance` (default `20`) scales it. Default `duration=0.4`, `ease='power3.out'`. Used for route transitions and list-item entry.

### `pulse`

Quick scale `1 → 1.05 → 1` with `yoyo` and `repeat=1`, duration `0.15`. Used for positive-feedback nudges (correct answer, daily goal reached).

## Reduced-motion guard

```typescript
export const REDUCED_MOTION_MEDIA='(prefers-reduced-motion: reduce)';
export function prefersReducedMotion(window: Window): boolean{
    return window.matchMedia(REDUCED_MOTION_MEDIA).matches;
}
```

Callers pass the `gsap` timeline only when `prefersReducedMotion(window)` returns `false`. When the timeline is absent, the motion utilities resolve immediately without touching the DOM, so the visual state is correct and the call sites stay unconditional.

## Card flip animation

The `Flashcard` component animates a 3D flip on reveal: the front face rotates `rotateY: 0 → 180` while the back face rotates `180 → 0`, both with `power2.inOut` over `0.4s`. The flip is suppressed in reduced-motion mode (the card just swaps content instantly) and is announced via an `aria-live` region so screen-reader users know the answer was revealed (see [Accessibility](./accessibility.md)).

## Confetti (`components/shared/Confetti.tsx`)

Canvas-based confetti fired on level-up and achievement unlock. 80 particles spawn from the centre of the canvas with random angles, gravity (`vy += 0.15` per frame), and rotation. The colours are the brand palette (`#0C4A33`, `#F0FDF7`, `#10B981`, `#FBBF24`, `#F87171`, `#60A5FA`). The animation loop runs via `requestAnimationFrame` and cleans up when the last particle leaves the canvas.

```typescript
interface Particle{
    x: number;
    y: number;
    vx: number;
    vy: number;
    color: string;
    rotation: number;
    rotationSpeed: number;
    size: number;
}
```

`Confetti` is suppressed in high-contrast mode — it returns just its `children` without the canvas overlay — because high-contrast users have explicitly opted into a minimal, distraction-free presentation. The canvas itself is `aria-hidden="true"` so screen readers ignore it.

## Route and list transitions

Route changes use a `slideIn` with `direction='up'` so the new page appears to rise into place. List items in `DeckGrid` and the stats dashboard stagger their `fadeIn` with a small per-item `delay` so long lists don't pop in all at once. Stagger delays are capped so very long lists finish in well under a second.

## Best practices enforced

- **No layout thrash** — animations only touch `transform` and `opacity` (the composited properties); the layout box is never reflowed mid-animation.
- **Cleanup on unmount** — every animation that returns a `Promise` is awaited or cancelled; `Confetti` cancels its `requestAnimationFrame` handle in the `useEffect` cleanup.
- **Deterministic in tests** — passing no `timeline` makes the motion utilities synchronous no-ops, so component tests don't need to wait for animation frames.

## Cross-links

- [Accessibility](./accessibility.md) — reduced-motion and high-contrast handling.
- [Component Tree](./component-tree.md) — where `Confetti` and `Flashcard` live.
- [Gamification](../backend/gamification.md) — level-up events trigger `Confetti`.
