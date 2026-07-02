import type {ReactNode} from 'react';
import {useLocalization} from '../../hooks/useLocalization';
interface EmptyStateProps{
    icon?: ReactNode;
    title?: string;
    description?: string;
    actionLabel?: string;
    onAction?: () => void;
}
export function EmptyState({icon, title, description, actionLabel, onAction}: EmptyStateProps){
    const {t}=useLocalization();
    return (
        <div
            role="status"
            className="flex flex-col items-center gap-3 rounded-lg border border-dashed border-[var(--color-text-muted)] bg-surface p-8 text-center"
        >
            {icon && <div className="text-4xl" aria-hidden="true">{icon}</div>}
            {title && <h2 className="text-lg font-semibold text-[var(--color-text)]">{title}</h2>}
            {description && <p className="max-w-md text-sm text-[var(--color-text-muted)]">{description}</p>}
            {actionLabel && onAction && (
                <button
                    type="button"
                    onClick={onAction}
                    className="rounded bg-primary px-4 py-2 text-sm font-medium text-white transition hover:bg-primary-dark"
                >
                    {actionLabel ?? t('common.create')}
                </button>
            )}
        </div>
    );
}
