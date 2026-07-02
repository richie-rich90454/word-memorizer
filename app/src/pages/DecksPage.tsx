import {useState} from 'react';
import {useDecks} from '../hooks/useDecks';
import {useLocalization} from '../hooks/useLocalization';
import {DeckGrid} from '../components/decks/DeckGrid';
import {DeckEmptyState} from '../components/decks/DeckEmptyState';
import {CardEditorModal} from '../components/cards/CardEditorModal';
import {createCard, listCards} from '../api/endpoints/cards';
import type {Card, Deck, WordEntry} from '../api/types';
interface DecksPageProps{
    profileId: number;
}
export function DecksPage({profileId}: DecksPageProps){
    const {t}=useLocalization();
    const {decks, createDeck, isLoading}=useDecks(profileId);
    const [selectedDeck, setSelectedDeck]=useState<Deck|null>(null);
    const [cards, setCards]=useState<Card[]>([]);
    const [cardEditorOpen, setCardEditorOpen]=useState(false);
    const [deckNameInput, setDeckNameInput]=useState('');
    const [showCreateDeck, setShowCreateDeck]=useState(false);
    const handleDeckClick=async (deck: Deck) => {
        setSelectedDeck(deck);
        try{
            const list=await listCards(deck.id);
            setCards(list);
        }
        catch{
            setCards([]);
        }
    };
    const handleCreateDeck=async () => {
        if(deckNameInput.trim().length===0){
            return;
        }
        await createDeck({name: deckNameInput.trim(), sourceLang: 'en', targetLang: 'en'});
        setDeckNameInput('');
        setShowCreateDeck(false);
    };
    const handleCreateCard=async (spelling: string, data: WordEntry) => {
        if(!selectedDeck){
            return;
        }
        await createCard(selectedDeck.id, spelling, data, [], []);
        const list=await listCards(selectedDeck.id);
        setCards(list);
    };
    if(selectedDeck){
        return (
            <section aria-label={selectedDeck.name} className="flex flex-col gap-4 p-4">
                <header className="flex items-center justify-between gap-2">
                    <div className="flex flex-col gap-0.5">
                        <h1 className="text-2xl font-bold text-[var(--color-text)]">{selectedDeck.name}</h1>
                        <p className="text-xs text-[var(--color-text-muted)]">{t('deck.card.count', {count: cards.length})}</p>
                    </div>
                    <div className="flex gap-2">
                        <button
                            type="button"
                            onClick={() => setCardEditorOpen(true)}
                            className="rounded bg-primary px-3 py-1.5 text-sm font-medium text-white transition hover:bg-primary-dark"
                        >
                            {t('card.create')}
                        </button>
                        <button
                            type="button"
                            onClick={() => setSelectedDeck(null)}
                            className="rounded border border-[var(--color-text-muted)] px-3 py-1.5 text-sm text-[var(--color-text)] transition hover:bg-primary-light"
                        >
                            {t('onboarding.back')}
                        </button>
                    </div>
                </header>
                {cards.length===0 ? (
                    <DeckEmptyState onCreate={() => setCardEditorOpen(true)}/>
                ) : (
                    <ul className="flex flex-col gap-2" role="list">
                        {cards.map((card) => (
                            <li key={card.id} className="rounded border border-[var(--color-text-muted)] bg-surface p-3">
                                <div className="font-semibold text-[var(--color-text)]">{card.data.spelling}</div>
                                {card.data.pos_entries[0]?.definitions[0] && (
                                    <p className="text-sm text-[var(--color-text-muted)]">{card.data.pos_entries[0].definitions[0].text}</p>
                                )}
                            </li>
                        ))}
                    </ul>
                )}
                <CardEditorModal
                    open={cardEditorOpen}
                    onOpenChange={setCardEditorOpen}
                    onSubmit={handleCreateCard}
                />
            </section>
        );
    }
    return (
        <section aria-label={t('nav.decks')} className="flex flex-col gap-4 p-4">
            <header className="flex items-center justify-between gap-2">
                <h1 className="text-2xl font-bold text-[var(--color-text)]">{t('nav.decks')}</h1>
                <button
                    type="button"
                    onClick={() => setShowCreateDeck(true)}
                    className="rounded bg-primary px-3 py-1.5 text-sm font-medium text-white transition hover:bg-primary-dark"
                >
                    {t('deck.create')}
                </button>
            </header>
            {showCreateDeck && (
                <form
                    onSubmit={(e) => {
                        e.preventDefault();
                        void handleCreateDeck();
                    }}
                    className="flex gap-2 rounded-lg border border-[var(--color-text-muted)] bg-surface p-3"
                >
                    <input
                        type="text"
                        value={deckNameInput}
                        onChange={(e) => setDeckNameInput(e.target.value)}
                        placeholder={t('deck.create')}
                        autoFocus
                        className="flex-1 rounded border border-[var(--color-text-muted)] bg-bg px-3 py-2 text-sm text-[var(--color-text)] focus:border-primary focus:outline-none focus:ring-1 focus:ring-primary"
                    />
                    <button
                        type="submit"
                        disabled={deckNameInput.trim().length===0}
                        className="rounded bg-primary px-3 py-2 text-sm font-medium text-white transition hover:bg-primary-dark disabled:opacity-50"
                    >
                        {t('common.save')}
                    </button>
                    <button
                        type="button"
                        onClick={() => setShowCreateDeck(false)}
                        className="rounded border border-[var(--color-text-muted)] px-3 py-2 text-sm text-[var(--color-text)] transition hover:bg-primary-light"
                    >
                        {t('common.cancel')}
                    </button>
                </form>
            )}
            <DeckGrid
                decks={decks}
                isLoading={isLoading}
                onDeckClick={(deck) => void handleDeckClick(deck)}
                onCreate={() => setShowCreateDeck(true)}
            />
        </section>
    );
}
