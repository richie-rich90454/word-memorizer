import {useProfiles} from '../../hooks/useProfiles';
import {useLocalization} from '../../hooks/useLocalization';
import type {Profile} from '../../api/types';
interface StudySettingsProps{
    profileId: number|null;
}
const DAILY_GOALS=[10, 20, 30, 50, 100];
export function StudySettings({profileId}: StudySettingsProps){
    const {t}=useLocalization();
    const {profiles, updateProfile}=useProfiles();
    const current: Profile|undefined=profiles.find((p) => p.id===profileId);
    const handleDailyGoal=async (xp: number) => {
        if(!current){
            return;
        }
        await updateProfile({id: current.id, name: current.name});
        // backend does not expose daily_goal_xp update yet; placeholder for future command
        void xp;
    };
    return (
        <section className="flex flex-col gap-4 rounded-lg border border-[var(--color-text-muted)] bg-surface p-4">
            <h2 className="text-lg font-semibold text-[var(--color-text)]">{t('settings.study.title')}</h2>
            {!current ? (
                <p className="text-sm text-[var(--color-text-muted)]">{t('settings.study.no_profile')}</p>
            ) : (
                <fieldset className="flex flex-col gap-2">
                    <legend className="mb-1 text-sm text-[var(--color-text)]">{t('settings.study.daily_goal')}</legend>
                    <div className="flex flex-wrap gap-2">
                        {DAILY_GOALS.map((goal) => (
                            <button
                                key={goal}
                                type="button"
                                onClick={() => void handleDailyGoal(goal)}
                                className={`rounded px-3 py-1 text-sm transition ${current.daily_goal_xp===goal ? 'bg-primary text-white' : 'border border-[var(--color-text-muted)] text-[var(--color-text)] hover:border-primary'}`}
                            >
                                {t('settings.study.xp_per_day', {count: goal})}
                            </button>
                        ))}
                    </div>
                    <p className="text-xs text-[var(--color-text-muted)]">{t('settings.study.daily_goal_hint')}</p>
                </fieldset>
            )}
        </section>
    );
}
