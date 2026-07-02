import {useLocalization} from '../../hooks/useLocalization';
interface DeckEmptyStateProps{
    onCreate?: () => void;
}
export function DeckEmptyState({onCreate}: DeckEmptyStateProps){
    const {t}=useLocalization();
    return (
        <div
            role="status"
            className="flex flex-col items-center gap-4 rounded-lg border border-dashed border-[var(--color-text-muted)] bg-surface p-8 text-center"
        >
            <div className="text-4xl" aria-hidden="true">📚</div>
            <h2 className="text-lg font-semibold text-[var(--color-text)]">{t('deck.empty.title')}</h2>
            <p className="max-w-md text-sm text-[var(--color-text-muted)]">{t('deck.empty.description')}</p>
            {onCreate && (
                <button
                    type="button"
                    onClick={onCreate}
                    className="rounded bg-primary px-4 py-2 text-sm font-medium text-white transition hover:bg-primary-dark focus:outline-none focus:ring-2 focus:ring-primary"
                >
                    {t('deck.empty.create_button')}
                </button>
            )}
        </div>
    );
}
