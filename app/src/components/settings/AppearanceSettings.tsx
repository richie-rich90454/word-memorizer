import {useUiStore, type Theme} from '../../stores/uiStore';
import {useLocalization} from '../../hooks/useLocalization';
interface AppearanceSettingsProps{
    profileId?: number|null;
}
const FONT_SIZES=[14, 16, 18, 20, 24];
export function AppearanceSettings({profileId}: AppearanceSettingsProps){
    void profileId;
    const {t}=useLocalization();
    const {theme, highContrast, fontSize, setTheme, toggleTheme, setHighContrast, setFontSize}=useUiStore();
    return (
        <section className="flex flex-col gap-4 rounded-lg border border-[var(--color-text-muted)] bg-surface p-4">
            <h2 className="text-lg font-semibold text-[var(--color-text)]">{t('settings.appearance.title')}</h2>
            <div className="flex items-center justify-between gap-2">
                <label htmlFor="theme-toggle" className="text-sm text-[var(--color-text)]">{t('settings.appearance.theme')}</label>
                <button
                    id="theme-toggle"
                    type="button"
                    role="switch"
                    aria-checked={theme==='dark'}
                    onClick={toggleTheme}
                    className="relative h-6 w-12 rounded-full bg-primary-light transition data-[state=checked]:bg-primary"
                    data-state={theme==='dark' ? 'checked' : 'unchecked'}
                >
                    <span
                        className="absolute top-0.5 h-5 w-5 rounded-full bg-white transition"
                        style={{left: theme==='dark' ? '1.5rem' : '0.125rem'}}
                    />
                </button>
            </div>
            <fieldset className="flex flex-col gap-2">
                <legend className="mb-1 text-sm text-[var(--color-text)]">{t('settings.appearance.theme_choose')}</legend>
                <div className="flex gap-2">
                    {(['light', 'dark'] as Theme[]).map((option) => (
                        <label key={option} className="flex items-center gap-1 text-sm text-[var(--color-text)]">
                            <input
                                type="radio"
                                name="theme"
                                value={option}
                                checked={theme===option}
                                onChange={() => setTheme(option)}
                            />
                            <span>{t(`settings.appearance.theme_${option}`)}</span>
                        </label>
                    ))}
                </div>
            </fieldset>
            <div className="flex items-center justify-between gap-2">
                <label htmlFor="contrast-toggle" className="text-sm text-[var(--color-text)]">{t('settings.appearance.high_contrast')}</label>
                <button
                    id="contrast-toggle"
                    type="button"
                    role="switch"
                    aria-checked={highContrast}
                    onClick={() => setHighContrast(!highContrast)}
                    className="relative h-6 w-12 rounded-full bg-primary-light transition data-[state=checked]:bg-primary"
                    data-state={highContrast ? 'checked' : 'unchecked'}
                >
                    <span
                        className="absolute top-0.5 h-5 w-5 rounded-full bg-white transition"
                        style={{left: highContrast ? '1.5rem' : '0.125rem'}}
                    />
                </button>
            </div>
            <fieldset className="flex flex-col gap-2">
                <legend className="mb-1 text-sm text-[var(--color-text)]">{t('settings.appearance.font_size')}</legend>
                <div className="flex gap-2">
                    {FONT_SIZES.map((size) => (
                        <label key={size} className="flex items-center gap-1 text-sm text-[var(--color-text)]">
                            <input
                                type="radio"
                                name="font-size"
                                value={size}
                                checked={fontSize===size}
                                onChange={() => setFontSize(size)}
                            />
                            <span>{size}px</span>
                        </label>
                    ))}
                </div>
            </fieldset>
        </section>
    );
}
