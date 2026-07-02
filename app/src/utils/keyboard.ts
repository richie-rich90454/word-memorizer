export type Modifier='ctrl'|'alt'|'shift'|'meta';
export interface KeyboardShortcut{
    key: string;
    modifiers?: Modifier[];
    description?: string;
}
export interface KeyboardEventLike{
    key: string;
    ctrlKey: boolean;
    altKey: boolean;
    shiftKey: boolean;
    metaKey: boolean;
}
export function matchesShortcut(event: KeyboardEventLike, shortcut: KeyboardShortcut): boolean{
    if(event.key.toLowerCase()!==shortcut.key.toLowerCase()){
        return false;
    }
    const mods=shortcut.modifiers ?? [];
    const expected={
        ctrl: mods.includes('ctrl'),
        alt: mods.includes('alt'),
        shift: mods.includes('shift'),
        meta: mods.includes('meta'),
    };
    return event.ctrlKey===expected.ctrl
        && event.altKey===expected.alt
        && event.shiftKey===expected.shift
        && event.metaKey===expected.meta;
}
export function isTextInput(element: EventTarget|null): boolean{
    if(!(element instanceof HTMLElement)){
        return false;
    }
    const tag=element.tagName.toLowerCase();
    if(tag==='input'){
        const type=(element as HTMLInputElement).type.toLowerCase();
        return ['text', 'search', 'email', 'url', 'password', 'tel', 'number'].includes(type);
    }
    return tag==='textarea'||element.isContentEditable;
}
export function formatShortcut(shortcut: KeyboardShortcut): string{
    const mods=shortcut.modifiers ?? [];
    const parts=[
        ...mods.map((m) => MODIFIER_LABELS[m]),
        shortcut.key.toUpperCase(),
    ];
    return parts.join('+');
}
const MODIFIER_LABELS: Record<Modifier, string>={
    ctrl: 'Ctrl',
    alt: 'Alt',
    shift: 'Shift',
    meta: 'Meta',
};
export const SHORTCUT_HELP: KeyboardShortcut={
    key: '?',
    modifiers: [],
    description: 'Toggle shortcut help',
};
export const SHORTCUT_NAV_DECKS: KeyboardShortcut={
    key: 'd',
    description: 'Go to decks',
};
export const SHORTCUT_NAV_REVIEW: KeyboardShortcut={
    key: 'r',
    description: 'Go to review',
};
export const SHORTCUT_NAV_STATS: KeyboardShortcut={
    key: 's',
    description: 'Go to stats',
};
