import {useLocalization} from '../../hooks/useLocalization';
interface LanguageSettingsProps{
    profileId?: number|null;
}
const FALLBACK_LOCALES=[
    {code: 'en', name: 'English'},
    {code: 'zh', name: '中文'},
    {code: 'de', name: 'Deutsch'},
    {code: 'fr', name: 'Français'},
    {code: 'ja', name: '日本語'},
    {code: 'ko', name: '한국어'},
    {code: 'es', name: 'Español'},
    {code: 'vi', name: 'Tiếng Việt'},
];
export function LanguageSettings({profileId}: LanguageSettingsProps){
    void profileId;
    const {t, locale, locales, setLocale}=useLocalization();
    const available=locales.length>0 ? locales : FALLBACK_LOCALES;
    return (
        <section className="flex flex-col gap-4 rounded-lg border border-[var(--color-text-muted)] bg-surface p-4">
            <h2 className="text-lg font-semibold text-[var(--color-text)]">{t('settings.language.title')}</h2>
            <p className="text-sm text-[var(--color-text-muted)]">{t('settings.language.description')}</p>
            <ul className="grid grid-cols-2 gap-2 sm:grid-cols-4" role="list">
                {available.map((option) => (
                    <li key={option.code}>
                        <button
                            type="button"
                            onClick={() => void setLocale(option.code)}
                            aria-pressed={locale===option.code}
                            className={`w-full rounded border px-3 py-2 text-sm transition ${locale===option.code ? 'border-primary bg-primary-light text-primary' : 'border-[var(--color-text-muted)] text-[var(--color-text)] hover:border-primary'}`}
                        >
                            <div className="flex flex-col items-center gap-0.5">
                                <span className="font-medium">{option.name}</span>
                                <span className="text-xs text-[var(--color-text-muted)]">{option.code}</span>
                            </div>
                        </button>
                    </li>
                ))}
            </ul>
        </section>
    );
}
