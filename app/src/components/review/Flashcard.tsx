import {useState} from 'react';
import {useLocalization} from '../../hooks/useLocalization';
import type {Question} from '../../api/types';
import {GradeButtons} from './GradeButtons';
import type {Grade} from '../../api/types';
interface FlashcardProps{
    question: Question;
    onSubmit: (grade: Grade) => void;
    disabled?: boolean;
}
export function Flashcard({question, onSubmit, disabled}: FlashcardProps){
    const {t}=useLocalization();
    const [revealed, setRevealed]=useState(false);
    const handleReveal=() => setRevealed(true);
    const handleGrade=(grade: Grade) => {
        setRevealed(false);
        onSubmit(grade);
    };
    return (
        <article className="flex flex-col gap-4 rounded-lg border border-[var(--color-text-muted)] bg-surface p-6">
            <header className="flex items-center justify-between gap-2">
                <span className="rounded bg-primary-light px-2 py-0.5 text-xs uppercase text-primary">{question.skill}</span>
                <span className="text-xs text-[var(--color-text-muted)]">{t('review.mode.flashcard')}</span>
            </header>
            <section aria-label={t('review.prompt')}>
                <p className="text-xl font-medium text-[var(--color-text)]">{question.prompt}</p>
            </section>
            {!revealed ? (
                <button
                    type="button"
                    onClick={handleReveal}
                    disabled={disabled}
                    className="self-start rounded bg-primary px-4 py-2 text-sm font-medium text-white transition hover:bg-primary-dark disabled:opacity-50"
                >
                    {t('review.show_answer')}
                </button>
            ) : (
                <>
                    {question.expected_answer && (
                        <section aria-label={t('review.answer')} className="rounded border border-primary-light bg-primary-light/30 p-4">
                            <p className="text-lg text-[var(--color-text)]">{question.expected_answer}</p>
                        </section>
                    )}
                    <GradeButtons onGrade={handleGrade} disabled={disabled}/>
                </>
            )}
        </article>
    );
}
