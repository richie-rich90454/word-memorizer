import {useLocalization} from '../../hooks/useLocalization';
export function LeaderboardPlaceholder(){
    const {t}=useLocalization();
    return (
        <section
            aria-label={t('stats.leaderboard')}
            className="flex flex-col items-center gap-2 rounded-lg border border-dashed border-[var(--color-text-muted)] bg-surface p-6 text-center"
        >
            <div className="text-3xl" aria-hidden="true">🏆</div>
            <h2 className="text-base font-semibold text-[var(--color-text)]">{t('stats.leaderboard')}</h2>
            <p className="max-w-md text-sm text-[var(--color-text-muted)]">{t('stats.leaderboard_placeholder')}</p>
            <span className="rounded bg-primary-light px-3 py-1 text-xs uppercase text-primary">{t('common.coming_soon')}</span>
        </section>
    );
}
