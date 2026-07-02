import {useState} from 'react';
import {useLocalization} from '../../hooks/useLocalization';
interface GamificationSettingsProps{
    profileId?: number|null;
}
export function GamificationSettings({profileId}: GamificationSettingsProps){
    void profileId;
    const {t}=useLocalization();
    const [gamificationEnabled, setGamificationEnabled]=useState(true);
    const [streakFreezes, setStreakFreezes]=useState(true);
    const [achievementsNotifications, setAchievementsNotifications]=useState(true);
    return (
        <section className="flex flex-col gap-4 rounded-lg border border-[var(--color-text-muted)] bg-surface p-4">
            <h2 className="text-lg font-semibold text-[var(--color-text)]">{t('settings.gamification.title')}</h2>
            <ToggleRow
                label={t('settings.gamification.enable')}
                description={t('settings.gamification.enable_desc')}
                checked={gamificationEnabled}
                onChange={setGamificationEnabled}
            />
            <ToggleRow
                label={t('settings.gamification.streak_freezes')}
                description={t('settings.gamification.streak_freezes_desc')}
                checked={streakFreezes}
                onChange={setStreakFreezes}
            />
            <ToggleRow
                label={t('settings.gamification.achievements_notifications')}
                description={t('settings.gamification.achievements_notifications_desc')}
                checked={achievementsNotifications}
                onChange={setAchievementsNotifications}
            />
        </section>
    );
}
interface ToggleRowProps{
    label: string;
    description: string;
    checked: boolean;
    onChange: (next: boolean) => void;
}
function ToggleRow({label, description, checked, onChange}: ToggleRowProps){
    return (
        <div className="flex items-start justify-between gap-3">
            <div className="flex flex-col gap-0.5">
                <span className="text-sm font-medium text-[var(--color-text)]">{label}</span>
                <span className="text-xs text-[var(--color-text-muted)]">{description}</span>
            </div>
            <button
                type="button"
                role="switch"
                aria-checked={checked}
                aria-label={label}
                onClick={() => onChange(!checked)}
                className="relative mt-1 h-6 w-12 shrink-0 rounded-full bg-primary-light transition data-[state=checked]:bg-primary"
                data-state={checked ? 'checked' : 'unchecked'}
            >
                <span
                    className="absolute top-0.5 h-5 w-5 rounded-full bg-white transition"
                    style={{left: checked ? '1.5rem' : '0.125rem'}}
                />
            </button>
        </div>
    );
}
