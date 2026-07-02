# Component Tree

`word-memorizer`'s React frontend is a **thin UI** that only renders declarative schemas received via Tauri IPC. All business state lives in Rust; React holds only ephemeral UI state (active tab, modal open). This page documents the component hierarchy and the role of each group. See [Architecture Overview](../architecture/overview.md) for the workspace-level flow and [AGENTS.md §6](../../AGENTS.md) for the thin-UI contract.

## Top-level wiring

`App` (`app/src/App.tsx`) sets up the providers and routes:

- `QueryClientProvider` (TanStack React Query) — server-state cache for IPC calls.
- `HashRouter` — client-side routing inside the Tauri webview.
- `RoutedApp` — declares the routes (`/decks`, `/review`, `/stats`, `/settings`), each guarded by `ProfileGate`.
- `ProfileGate` — fetches profiles via `useProfiles`; if empty, renders `OnboardingWizard`; otherwise renders the matched page with `profileId`.

```typescript
<QueryClientProvider client={client}>
    <HashRouter>
        <RoutedApp/>
    </HashRouter>
</QueryClientProvider>
```

## Layout

`AppShell` (`app/src/components/layout/AppShell.tsx`) is the persistent shell wrapping every route via `<Outlet/>`. It:

- Reads `theme`, `highContrast`, and `fontSize` from `useUiStore` and applies them as `data-theme`, `data-contrast`, and an inline `fontSize` style on the root `<div>`.
- Loads localised strings and the locale list on mount via `useLocalization`.
- Renders a skip-link (`<a href="#main-content">`) for screen readers.
- Renders `Sidebar` (desktop) and `BottomTabBar` (mobile).

`Sidebar` exposes navigation to `/decks`, `/review`, `/stats`, `/settings` via `NavLink` with localised `aria-label`s. `BottomTabBar` mirrors the same items for narrow viewports. `ResizablePanel` provides the resizable split layout used by the deck/review panes.

## Pages

| Route | Component | Role |
|-------|-----------|------|
| `/decks` | `DecksPage` | Lists decks for the active profile; entry point for creating/editing decks. |
| `/review` | `ReviewPage` | Drives a study session via `useReviewSession`. |
| `/stats` | `StatsDashboard` | Shows level, streak, XP, achievements. |
| `/settings` | `SettingsPage` | Tabbed settings (appearance, study, audio, gamification, plugins, backup, language). |

## Deck components (`components/decks/`)

- `DeckGrid` — responsive grid of `DeckCard` entries.
- `DeckCard` — single deck tile with progress bar; opens the card editor on click.
- `DeckEmptyState` — first-run placeholder with a "Create your first deck" action.

## Card components (`components/cards/`)

- `CardEditorModal` — popup editor for adding/editing cards with dynamic POS entries and an auto-lookup button that calls the dictionary composite.
- `CardDetail` — read-only card viewer used inside the deck list.

## Review components (`components/review/`)

The review session renders different widgets based on the `Question.question_type` and `render_schema`:

- `ReviewSession` — orchestrates the session, drives `useReviewSession`, and renders the correct question widget.
- `Flashcard` — front/back flip card for `classic_flashcard`.
- `TypedInput` — text input for `typed_production` and `listening_typed`.
- `MultipleChoice` — option list for `listening_mc` and any MC-style mode.
- `ListeningChoice` — audio player + multiple choice.
- `ListeningTyped` — audio player + typed input.
- `GradeButtons` — 0–5 grade buttons with half-step support (see [SM-2 SRS Engine](../backend/srs-engine.md) `Grade` enum).
- `SessionEndScreen` — summary stats + next actions.

## Stats components (`components/stats/`)

- `StatsDashboard` — top-level stats view.
- `ProgressChart` — review progress over time.
- `LeaderboardPlaceholder` — "Coming soon" placeholder reserved for SaaS community features (see [AGENTS.md §12](../../AGENTS.md)).

## Settings components (`components/settings/`)

`SettingsPage` renders tabbed sections:

- `AppearanceSettings` — theme toggle, high-contrast mode, font size.
- `StudySettings` — per-mode defaults, daily goal.
- `AudioSettings` — TTS engine selection, voice picker, cache controls.
- `GamificationSettings` — daily goal, streak freeze pool.
- `PluginSettings` — enable/disable plugins, per-plugin settings schemas.
- `BackupSettings` — manual/automatic backup configuration.
- `LanguageSettings` — locale picker backed by `list_locales`.

## Shared components (`components/shared/`)

- `Tooltip` — Radix UI tooltip wrapper with localised labels.
- `KeyboardShortcutHint` — overlay listing all shortcuts (triggered by `?`).
- `Confetti` — canvas confetti on level-up (see [Animations](./animations.md)).
- `ProgressBar` — reusable progress indicator.
- `EmptyState` — generic empty-state placeholder.

## Onboarding (`components/onboarding/`)

`OnboardingWizard` runs on first launch (no profiles exist) and walks the learner through profile creation, locale selection, and an optional first deck.

## Hooks (`hooks/`)

Each hook wraps a Tauri `invoke` call and exposes the result via TanStack Query or local state:

- `useProfiles`, `useDecks`, `useReviewSession`, `useStats`, `useTts`, `usePlugins`, `useLocalization`.

The hooks are the only place `invoke` is called from — components never invoke IPC directly, keeping the transport swappable for the future SaaS reservation (see [Architecture Overview](../architecture/overview.md)).

## State

Business state lives in Rust. The frontend holds only ephemeral UI state in Zustand stores:

- `uiStore` — `theme`, `highContrast`, `fontSize` (persisted to `localStorage`).
- `useLocalizationStore` — current `locale`, loaded `strings`, `locales` list.

## Cross-links

- [Architecture Overview](../architecture/overview.md) — thin-UI contract and dependency flow.
- [Study Modes](../backend/study-modes.md) — the `render_schema` the review widgets consume.
- [Accessibility](./accessibility.md) — ARIA attributes and keyboard navigation.
- [i18n](../backend/i18n.md) — localised strings flow.
