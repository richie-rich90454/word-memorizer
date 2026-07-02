import {useEffect, useState} from 'react';
import {useReviewSession} from '../../hooks/useReviewSession';
import {useLocalization} from '../../hooks/useLocalization';
import type {Answer, Grade, Question} from '../../api/types';
import {Flashcard} from './Flashcard';
import {TypedInput} from './TypedInput';
import {MultipleChoice} from './MultipleChoice';
import {ListeningChoice} from './ListeningChoice';
import {ListeningTyped} from './ListeningTyped';
import {SessionEndScreen} from './SessionEndScreen';
interface ReviewSessionProps{
    profileId: number;
    cardIds: number[];
    modeId?: string;
    onExit?: () => void;
}
function gradeToAnswer(grade: Grade): Answer{
    return {text: grade, chosen_option: null};
}
function QuestionRenderer({question, onSubmit, disabled}: {question: Question; onSubmit: (answer: Answer) => void; disabled?: boolean}){
    switch(question.question_type){
        case 'FrontText':
            return <Flashcard question={question} onSubmit={(g) => onSubmit(gradeToAnswer(g))} disabled={disabled}/>;
        case 'TypedProduction':
            return <TypedInput question={question} onSubmit={(text) => onSubmit({text, chosen_option: null})} disabled={disabled}/>;
        case 'MultipleChoice':
            return <MultipleChoice question={question} onSubmit={(i) => onSubmit({text: '', chosen_option: i})} disabled={disabled}/>;
        case 'Audio':
            return <ListeningChoice question={question} onSubmit={(i) => onSubmit({text: '', chosen_option: i})} disabled={disabled}/>;
        case 'Cloze':
            return <ListeningTyped question={question} onSubmit={(text) => onSubmit({text, chosen_option: null})} disabled={disabled}/>;
        default:
            return <Flashcard question={question} onSubmit={(g) => onSubmit(gradeToAnswer(g))} disabled={disabled}/>;
    }
}
export function ReviewSession({profileId, cardIds, modeId='mixed', onExit}: ReviewSessionProps){
    const {t}=useLocalization();
    const session=useReviewSession();
    const [started, setStarted]=useState(false);
    useEffect(() => {
        if(!started && cardIds.length>0){
            void session.start(cardIds, modeId);
            setStarted(true);
        }
    }, [started, cardIds, modeId, session]);
    const handleSubmit=async (answer: Answer) => {
        await session.submit(answer);
    };
    const handleRestart=() => {
        session.reset();
        setStarted(false);
    };
    if(cardIds.length===0){
        return (
            <section className="flex flex-col items-center gap-4 rounded-lg border border-dashed border-[var(--color-text-muted)] bg-surface p-8 text-center">
                <h2 className="text-lg font-semibold text-[var(--color-text)]">{t('review.no_cards_title')}</h2>
                <p className="max-w-md text-sm text-[var(--color-text-muted)]">{t('review.no_cards_description')}</p>
                {onExit && (
                    <button
                        type="button"
                        onClick={onExit}
                        className="rounded border border-[var(--color-text-muted)] px-4 py-2 text-sm text-[var(--color-text)] transition hover:bg-primary-light"
                    >
                        {t('review.exit')}
                    </button>
                )}
            </section>
        );
    }
    if(session.error){
        return (
            <section role="alert" className="flex flex-col gap-2 rounded-lg border border-red-500 bg-red-50 p-6">
                <h2 className="text-lg font-semibold text-red-700">{t('review.error_title')}</h2>
                <p className="text-sm text-red-700">{session.error}</p>
                <button
                    type="button"
                    onClick={handleRestart}
                    className="self-start rounded bg-red-500 px-4 py-2 text-sm font-medium text-white transition hover:bg-red-600"
                >
                    {t('review.retry')}
                </button>
            </section>
        );
    }
    if(!session.question && started){
        return (
            <SessionEndScreen
                feedback={session.feedback}
                progress={session.progress}
                onRestart={handleRestart}
                onExit={onExit}
            />
        );
    }
    return (
        <section aria-label={t('review.session_label')} className="flex flex-col gap-4">
            {session.progress && (
                <div className="flex items-center gap-3" aria-label={t('review.progress_label')}>
                    <div className="h-1.5 flex-1 overflow-hidden rounded bg-primary-light">
                        <div
                            className="h-full bg-primary transition-all"
                            style={{width: `${session.progress.total>0 ? (session.progress.answered/session.progress.total)*100 : 0}%`}}
                        />
                    </div>
                    <span className="text-xs text-[var(--color-text-muted)]">
                        {session.progress.answered}/{session.progress.total}
                    </span>
                </div>
            )}
            {session.isLoading && !session.question ? (
                <div className="h-40 animate-pulse rounded-lg bg-primary-light/40" aria-busy="true"/>
            ) : session.question ? (
                <QuestionRenderer question={session.question} onSubmit={handleSubmit} disabled={session.isLoading}/>
            ) : null}
            {session.feedback && (
                <div
                    role="status"
                    className={`rounded-lg border p-4 ${session.feedback.correct ? 'border-green-500 bg-green-50' : 'border-red-500 bg-red-50'}`}
                >
                    <p className={`text-sm font-semibold ${session.feedback.correct ? 'text-green-700' : 'text-red-700'}`}>
                        {session.feedback.correct ? t('review.correct') : t('review.incorrect')}
                    </p>
                    {session.feedback.explanation && (
                        <p className="mt-1 text-sm text-[var(--color-text)]">{session.feedback.explanation}</p>
                    )}
                    <p className="mt-1 text-xs text-[var(--color-text-muted)]">
                        {t('review.xp_earned', {amount: session.feedback.xp_earned})}
                    </p>
                </div>
            )}
            <p className="sr-only" aria-live="polite">
                {profileId>0 && session.progress ? t('review.progress_sr', {answered: session.progress.answered, total: session.progress.total}) : ''}
            </p>
        </section>
    );
}
