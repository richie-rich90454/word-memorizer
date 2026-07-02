import * as Tabs from '@radix-ui/react-tabs';
import {useLocalization} from '../../hooks/useLocalization';
import {AppearanceSettings} from './AppearanceSettings';
import {StudySettings} from './StudySettings';
import {AudioSettings} from './AudioSettings';
import {GamificationSettings} from './GamificationSettings';
import {PluginSettings} from './PluginSettings';
import {BackupSettings} from './BackupSettings';
import {LanguageSettings} from './LanguageSettings';
interface SettingsPageProps{
    profileId: number|null;
}
const TABS=[
    {value: 'appearance', key: 'settings.tab.appearance', Component: AppearanceSettings},
    {value: 'study', key: 'settings.tab.study', Component: StudySettings},
    {value: 'audio', key: 'settings.tab.audio', Component: AudioSettings},
    {value: 'gamification', key: 'settings.tab.gamification', Component: GamificationSettings},
    {value: 'plugins', key: 'settings.tab.plugins', Component: PluginSettings},
    {value: 'backup', key: 'settings.tab.backup', Component: BackupSettings},
    {value: 'language', key: 'settings.tab.language', Component: LanguageSettings},
] as const;
export function SettingsPage({profileId}: SettingsPageProps){
    const {t}=useLocalization();
    return (
        <section aria-label={t('settings.label')} className="flex flex-col gap-4">
            <h1 className="text-2xl font-bold text-[var(--color-text)]">{t('settings.title')}</h1>
            <Tabs.Root defaultValue="appearance" className="flex flex-col gap-4">
                <Tabs.List
                    aria-label={t('settings.label')}
                    className="flex flex-wrap gap-1 rounded-lg border border-[var(--color-text-muted)] bg-surface p-1"
                >
                    {TABS.map((tab) => (
                        <Tabs.Trigger
                            key={tab.value}
                            value={tab.value}
                            className="rounded px-3 py-1.5 text-sm font-medium text-[var(--color-text-muted)] transition data-[state=active]:bg-primary data-[state=active]:text-white data-[state=active]:shadow"
                        >
                            {t(tab.key)}
                        </Tabs.Trigger>
                    ))}
                </Tabs.List>
                {TABS.map((tab) => {
                    const {Component}=tab;
                    return (
                        <Tabs.Content key={tab.value} value={tab.value} className="focus:outline-none">
                            <Component profileId={profileId}/>
                        </Tabs.Content>
                    );
                })}
            </Tabs.Root>
        </section>
    );
}
