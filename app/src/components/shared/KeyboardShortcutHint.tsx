import type {ReactNode} from 'react';
interface KeyboardShortcutHintProps{
    keys: string[];
    label?: string;
    children?: ReactNode;
}
export function KeyboardShortcutHint({keys, label, children}: KeyboardShortcutHintProps){
    return (
        <span className="inline-flex items-center gap-1 text-xs text-[var(--color-text-muted)]" aria-label={label}>
            {children}
            {label && <span className="sr-only">{label}</span>}
            <kbd className="flex gap-0.5">
                {keys.map((key, i) => (
                    <span
                        key={i}
                        className="rounded border border-[var(--color-text-muted)] bg-bg px-1.5 py-0.5 font-mono text-[10px] uppercase"
                    >
                        {key}
                    </span>
                ))}
            </kbd>
        </span>
    );
}
