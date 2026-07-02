import {useStats} from '../../hooks/useStats';
import {useLocalization} from '../../hooks/useLocalization';
import {ProgressChart} from './ProgressChart';
import {LeaderboardPlaceholder} from './LeaderboardPlaceholder';
interface StatsDashboardProps{
    profileId: number|null;
}
function StatCard({label, value, accent}: {label: string; value: string|number; accent?: string}){
    return (
        <div className="flex flex-col gap-1 rounded-lg border border-[var(--color-text-muted)] bg-surface p-4">
            <dt className="text-xs uppercase tracking-wide text-[var(--color-text-muted)]">{label}</dt>
            <dd className={`text-2xl font-bold ${accent ?? 'text-[var(--color-text)]'}`}>{value}</dd>
        </div>
    );
}
export function StatsDashboard({profileId}: StatsDashboardProps){
    const {t}=useLocalization();
    const {stats, achievements, isLoading, error}=useStats(profileId);
    if(profileId===null){
        return (
            <section className="flex items-center justify-center p-8 text-[var(--color-text-muted)]">
                {t('stats.no_profile')}
            </section>
        );
    }
    if(isLoading){
        return (
            <div className="flex flex-col gap-4" aria-busy="true">
                <div className="grid grid-cols-2 gap-4 sm:grid-cols-4">
                    {Array.from({length: 4}).map((_, i) => (
                        <div key={i} className="h-24 animate-pulse rounded-lg bg-primary-light/40"/>
                    ))}
                </div>
            </div>
        );
    }
    if(error){
        return (
            <section role="alert" className="rounded-lg border border-red-500 bg-red-50 p-4 text-red-700">
                {t('stats.error')}
            </section>
        );
    }
    return (
        <section className="flex flex-col gap-6" aria-label={t('stats.label')}>
            <h1 className="text-2xl font-bold text-[var(--color-text)]">{t('stats.title')}</h1>
            <dl className="grid grid-cols-2 gap-4 sm:grid-cols-4">
                <StatCard label={t('stats.total_xp')} value={stats?.total_xp ?? 0} accent="text-primary"/>
                <StatCard label={t('stats.current_streak')} value={stats?.current_streak ?? 0} accent="text-orange-600"/>
                <StatCard label={t('stats.longest_streak')} value={stats?.longest_streak ?? 0} accent="text-green-600"/>
                <StatCard label={t('stats.level')} value={stats?.level ?? 1} accent="text-primary"/>
            </dl>
            <ProgressChart profileId={profileId}/>
            <section aria-label={t('stats.achievements')} className="flex flex-col gap-2">
                <h2 className="text-lg font-semibold text-[var(--color-text)]">{t('stats.achievements')}</h2>
                {achievements.length===0 ? (
                    <p className="text-sm text-[var(--color-text-muted)]">{t('stats.no_achievements')}</p>
                ) : (
                    <ul className="grid grid-cols-1 gap-2 sm:grid-cols-2" role="list">
                        {achievements.map((ach) => (
                            <li key={ach.id} className={`flex flex-col gap-1 rounded-lg border p-3 ${ach.unlocked_at ? 'border-primary bg-primary-light/30' : 'border-[var(--color-text-muted)] bg-surface opacity-70'}`}>
                                <div className="flex items-center justify-between gap-2">
                                    <span className="font-semibold text-[var(--color-text)]">{ach.name}</span>
                                    {ach.unlocked_at && (
                                        <span className="rounded bg-primary px-2 py-0.5 text-xs text-white">{t('stats.unlocked')}</span>
                                    )}
                                </div>
                                <p className="text-xs text-[var(--color-text-muted)]">{ach.description}</p>
                            </li>
                        ))}
                    </ul>
                )}
            </section>
            <LeaderboardPlaceholder/>
        </section>
    );
}
