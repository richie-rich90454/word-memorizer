import {DeckCard} from './DeckCard';
import {DeckEmptyState} from './DeckEmptyState';
import type {Deck} from '../../api/types';
interface DeckGridProps{
    decks: Deck[];
    isLoading?: boolean;
    cardCounts?: Record<number, number>;
    onDeckClick?: (deck: Deck) => void;
    onCreate?: () => void;
}
export function DeckGrid({decks, isLoading, cardCounts, onDeckClick, onCreate}: DeckGridProps){
    if(isLoading){
        return (
            <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3" aria-busy="true">
                {Array.from({length: 3}).map((_, i) => (
                    <div key={i} className="h-32 animate-pulse rounded-lg bg-primary-light/40"/>
                ))}
            </div>
        );
    }
    if(decks.length===0){
        return <DeckEmptyState onCreate={onCreate}/>;
    }
    return (
        <ul className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3" role="list">
            {decks.map((deck) => (
                <li key={deck.id}>
                    <DeckCard
                        deck={deck}
                        cardCount={cardCounts?.[deck.id]}
                        onClick={onDeckClick}
                    />
                </li>
            ))}
        </ul>
    );
}
