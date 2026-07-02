import {useLocalization} from '../../hooks/useLocalization';
import type {Deck} from '../../api/types';
interface DeckCardProps{
    deck: Deck;
    cardCount?: number;
    progress?: number;
    onClick?: (deck: Deck) => void;
}
export function DeckCard({deck, cardCount, progress, onClick}: DeckCardProps){
    const {t}=useLocalization();
    const hasProgress=typeof progress==='number';
    const hasCount=typeof cardCount==='number';
    return (
        <button
            type="button"
            aria-label={t('deck.card.open', {name: deck.name})}
            onClick={() => onClick?.(deck)}
            className="flex w-full flex-col gap-2 rounded-lg border border-[var(--color-text-muted)] bg-surface p-4 text-left transition hover:border-primary hover:shadow-md focus:outline-none focus:ring-2 focus:ring-primary"
        >
            <div className="flex items-center justify-between gap-2">
                <span className="truncate text-base font-semibold text-[var(--color-text)]">{deck.name}</span>
                {deck.is_public && (
                    <span className="rounded bg-primary-light px-2 py-0.5 text-xs text-primary">{t('deck.card.public')}</span>
                )}
            </div>
            {deck.description && (
                <p className="line-clamp-2 text-sm text-[var(--color-text-muted)]">{deck.description}</p>
            )}
            <div className="mt-1 text-xs text-[var(--color-text-muted)]">
                {hasCount ? t('deck.card.count', {count: cardCount as number}) : t('deck.card.count_unknown')}
            </div>
            <div className="mt-2 h-1.5 w-full overflow-hidden rounded bg-primary-light">
                <div
                    className="h-full bg-primary transition-all"
                    style={{width: `${hasProgress ? Math.min(100, Math.max(0, progress as number)) : 0}%`}}
                    aria-hidden={!hasProgress}
                />
            </div>
        </button>
    );
}
