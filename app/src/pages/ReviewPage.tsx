import {useEffect, useState} from 'react';
import {useNavigate} from 'react-router-dom';
import {useLocalization} from '../hooks/useLocalization';
import {ReviewSession} from '../components/review/ReviewSession';
import {getDueCards} from '../api/endpoints/review';
import type {CardWithMeta} from '../api/types';
interface ReviewPageProps{
    profileId: number;
}
export function ReviewPage({profileId}: ReviewPageProps){
    const {t}=useLocalization();
    const navigate=useNavigate();
    const [dueCards, setDueCards]=useState<CardWithMeta[]>([]);
    const [isLoading, setIsLoading]=useState(true);
    const [error, setError]=useState<string|null>(null);
    useEffect(() => {
        let cancelled=false;
        setIsLoading(true);
        setError(null);
        getDueCards(profileId, 50)
            .then((cards) => {
                if(!cancelled){
                    setDueCards(cards);
                    setIsLoading(false);
                }
            })
            .catch((e) => {
                if(!cancelled){
                    setError(e instanceof Error ? e.message : String(e));
                    setIsLoading(false);
                }
            });
        return () => {
            cancelled=true;
        };
    }, [profileId]);
    const cardIds=dueCards.map((c) => c.card.id);
    if(isLoading){
        return (
            <section aria-label={t('nav.review')} className="flex flex-col gap-4 p-4" aria-busy="true">
                <h1 className="text-2xl font-bold text-[var(--color-text)]">{t('nav.review')}</h1>
                <div className="h-40 animate-pulse rounded-lg bg-primary-light/40"/>
            </section>
        );
    }
    if(error){
        return (
            <section role="alert" className="m-4 rounded-lg border border-red-500 bg-red-50 p-4 text-red-700">
                <h2 className="font-semibold">{t('review.error_title')}</h2>
                <p className="mt-1 text-sm">{error}</p>
            </section>
        );
    }
    return (
        <section aria-label={t('nav.review')} className="flex flex-col gap-4 p-4">
            <h1 className="text-2xl font-bold text-[var(--color-text)]">{t('nav.review')}</h1>
            <ReviewSession
                profileId={profileId}
                cardIds={cardIds}
                onExit={() => navigate('/decks')}
            />
        </section>
    );
}
