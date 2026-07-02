import {useLocalization} from '../../hooks/useLocalization';
import type {Feedback, SessionProgress} from '../../api/types';
interface SessionEndScreenProps{
    feedback?: Feedback|null;
    progress: SessionProgress|null;
    onRestart?: () => void;
    onExit?: () => void;
}
export function SessionEndScreen({feedback, progress, onRestart, onExit}: SessionEndScreenProps){
    const {t}=useLocalization();
    const total=progress?.total ?? 0;
    const answered=progress?.answered ?? 0;
    const correct=progress?.correct ?? 0;
    const accuracy=answered>0 ? Math.round((correct/answered)*100) : 0;
    return (
        <section className="flex flex-col items-center gap-4 rounded-lg border border-[var(--color-text-muted)] bg-surface p-8 text-center">
            <div className="text-5xl" aria-hidden="true">{accuracy>=80 ? '🎉' : accuracy>=50 ? '👍' : '💪'}</div>
            <h2 className="text-2xl font-bold text-[var(--color-text)]">{t('review.session_complete')}</h2>
            <dl className="grid grid-cols-3 gap-4 text-center">
                <div className="flex flex-col">
                    <dt className="text-xs uppercase text-[var(--color-text-muted)]">{t('review.stats_answered')}</dt>
                    <dd className="text-xl font-semibold text-[var(--color-text)]">{answered}/{total}</dd>
                </div>
                <div className="flex flex-col">
                    <dt className="text-xs uppercase text-[var(--color-text-muted)]">{t('review.stats_correct')}</dt>
                    <dd className="text-xl font-semibold text-green-600">{correct}</dd>
                </div>
                <div className="flex flex-col">
                    <dt className="text-xs uppercase text-[var(--color-text-muted)]">{t('review.stats_accuracy')}</dt>
                    <dd className="text-xl font-semibold text-primary">{accuracy}%</dd>
                </div>
            </dl>
            {feedback && (
                <p className="text-sm text-[var(--color-text-muted)]">
                    {t('review.xp_earned', {amount: feedback.xp_earned})}
                </p>
            )}
            <div className="mt-2 flex gap-2">
                {onRestart && (
                    <button
                        type="button"
                        onClick={onRestart}
                        className="rounded bg-primary px-4 py-2 text-sm font-medium text-white transition hover:bg-primary-dark"
                    >
                        {t('review.restart')}
                    </button>
                )}
                {onExit && (
                    <button
                        type="button"
                        onClick={onExit}
                        className="rounded border border-[var(--color-text-muted)] px-4 py-2 text-sm font-medium text-[var(--color-text)] transition hover:bg-primary-light"
                    >
                        {t('review.exit')}
                    </button>
                )}
            </div>
        </section>
    );
}
