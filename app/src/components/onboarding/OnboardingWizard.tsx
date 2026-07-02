import {useState, type FormEvent} from 'react';
import {useProfiles} from '../../hooks/useProfiles';
import {useLocalization} from '../../hooks/useLocalization';
import {Confetti} from '../shared/Confetti';
const LANGUAGES=[
    {code: 'en', name: 'English'},
    {code: 'zh', name: '中文'},
    {code: 'de', name: 'Deutsch'},
    {code: 'fr', name: 'Français'},
    {code: 'ja', name: '日本語'},
    {code: 'ko', name: '한국어'},
    {code: 'es', name: 'Español'},
    {code: 'vi', name: 'Tiếng Việt'},
];
interface OnboardingWizardProps{
    onComplete?: (profileId: number) => void;
}
interface WizardState{
    step: number;
    name: string;
    nativeLang: string;
    targetLang: string;
}
export function OnboardingWizard({onComplete}: OnboardingWizardProps){
    const {t}=useLocalization();
    const {createProfile}=useProfiles();
    const [state, setState]=useState<WizardState>({
        step: 0,
        name: '',
        nativeLang: 'en',
        targetLang: 'en',
    });
    const [submitting, setSubmitting]=useState(false);
    const [error, setError]=useState<string|null>(null);
    const [celebrate, setCelebrate]=useState(false);
    const totalSteps=3;
    const next=() => setState((s) => ({...s, step: Math.min(totalSteps, s.step+1)}));
    const back=() => setState((s) => ({...s, step: Math.max(0, s.step-1)}));
    const handleSubmit=async (e: FormEvent) => {
        e.preventDefault();
        if(state.name.trim().length===0){
            return;
        }
        setSubmitting(true);
        setError(null);
        try{
            const profile=await createProfile({
                name: state.name.trim(),
                nativeLang: state.nativeLang,
                targetLang: state.targetLang,
            });
            setCelebrate(true);
            setTimeout(() => onComplete?.(profile.id), 1500);
        }
        catch(err){
            setError(err instanceof Error ? err.message : String(err));
        }
        finally{
            setSubmitting(false);
        }
    };
    return (
        <Confetti trigger={celebrate}>
            <section aria-label={t('onboarding.label')} className="mx-auto flex max-w-xl flex-col gap-6 p-6">
                <header className="flex flex-col gap-2 text-center">
                    <div className="text-4xl" aria-hidden="true">📖</div>
                    <h1 className="text-2xl font-bold text-[var(--color-text)]">{t('onboarding.welcome_title')}</h1>
                    <p className="text-sm text-[var(--color-text-muted)]">{t('onboarding.welcome_description')}</p>
                </header>
                <div className="flex items-center justify-center gap-1" role="progressbar" aria-valuenow={state.step+1} aria-valuemin={1} aria-valuemax={totalSteps+1}>
                    {Array.from({length: totalSteps+1}).map((_, i) => (
                        <span
                            key={i}
                            className={`h-1.5 rounded-full transition-all ${i<=state.step ? 'w-8 bg-primary' : 'w-4 bg-primary-light'}`}
                        />
                    ))}
                </div>
                <form onSubmit={handleSubmit} className="flex flex-col gap-4">
                    {state.step===0 && (
                        <div className="flex flex-col gap-3">
                            <h2 className="text-lg font-semibold text-[var(--color-text)]">{t('onboarding.name_step_title')}</h2>
                            <label className="flex flex-col gap-1 text-sm text-[var(--color-text)]">
                                <span>{t('onboarding.name_label')}</span>
                                <input
                                    type="text"
                                    value={state.name}
                                    onChange={(e) => setState((s) => ({...s, name: e.target.value}))}
                                    autoFocus
                                    required
                                    placeholder={t('onboarding.name_placeholder')}
                                    className="rounded border border-[var(--color-text-muted)] bg-bg px-3 py-2 text-[var(--color-text)] focus:border-primary focus:outline-none focus:ring-1 focus:ring-primary"
                                />
                            </label>
                        </div>
                    )}
                    {state.step===1 && (
                        <fieldset className="flex flex-col gap-2">
                            <legend className="text-lg font-semibold text-[var(--color-text)]">{t('onboarding.native_lang_title')}</legend>
                            <ul className="grid grid-cols-2 gap-2 sm:grid-cols-4" role="list">
                                {LANGUAGES.map((lang) => (
                                    <li key={lang.code}>
                                        <button
                                            type="button"
                                            onClick={() => setState((s) => ({...s, nativeLang: lang.code}))}
                                            aria-pressed={state.nativeLang===lang.code}
                                            className={`w-full rounded border px-3 py-2 text-sm transition ${state.nativeLang===lang.code ? 'border-primary bg-primary-light text-primary' : 'border-[var(--color-text-muted)] text-[var(--color-text)] hover:border-primary'}`}
                                        >
                                            {lang.name}
                                        </button>
                                    </li>
                                ))}
                            </ul>
                        </fieldset>
                    )}
                    {state.step===2 && (
                        <fieldset className="flex flex-col gap-2">
                            <legend className="text-lg font-semibold text-[var(--color-text)]">{t('onboarding.target_lang_title')}</legend>
                            <ul className="grid grid-cols-2 gap-2 sm:grid-cols-4" role="list">
                                {LANGUAGES.map((lang) => (
                                    <li key={lang.code}>
                                        <button
                                            type="button"
                                            onClick={() => setState((s) => ({...s, targetLang: lang.code}))}
                                            aria-pressed={state.targetLang===lang.code}
                                            className={`w-full rounded border px-3 py-2 text-sm transition ${state.targetLang===lang.code ? 'border-primary bg-primary-light text-primary' : 'border-[var(--color-text-muted)] text-[var(--color-text)] hover:border-primary'}`}
                                        >
                                            {lang.name}
                                        </button>
                                    </li>
                                ))}
                            </ul>
                        </fieldset>
                    )}
                    {state.step===3 && (
                        <div className="flex flex-col gap-3 rounded-lg border border-primary-light bg-primary-light/30 p-4">
                            <h2 className="text-lg font-semibold text-[var(--color-text)]">{t('onboarding.confirm_title')}</h2>
                            <dl className="grid grid-cols-2 gap-2 text-sm">
                                <dt className="font-semibold text-[var(--color-text-muted)]">{t('onboarding.name_label')}</dt>
                                <dd className="text-[var(--color-text)]">{state.name}</dd>
                                <dt className="font-semibold text-[var(--color-text-muted)]">{t('onboarding.native_lang_title')}</dt>
                                <dd className="text-[var(--color-text)]">{LANGUAGES.find((l) => l.code===state.nativeLang)?.name ?? state.nativeLang}</dd>
                                <dt className="font-semibold text-[var(--color-text-muted)]">{t('onboarding.target_lang_title')}</dt>
                                <dd className="text-[var(--color-text)]">{LANGUAGES.find((l) => l.code===state.targetLang)?.name ?? state.targetLang}</dd>
                            </dl>
                        </div>
                    )}
                    {error && (
                        <p role="alert" className="text-sm text-red-600">{error}</p>
                    )}
                    <div className="flex justify-between gap-2">
                        {state.step>0 && (
                            <button
                                type="button"
                                onClick={back}
                                disabled={submitting}
                                className="rounded border border-[var(--color-text-muted)] px-4 py-2 text-sm text-[var(--color-text)] transition hover:bg-primary-light disabled:opacity-50"
                            >
                                {t('onboarding.back')}
                            </button>
                        )}
                        {state.step<totalSteps && (
                            <button
                                type="button"
                                onClick={next}
                                disabled={state.step===0 && state.name.trim().length===0}
                                className="ml-auto rounded bg-primary px-4 py-2 text-sm font-medium text-white transition hover:bg-primary-dark disabled:opacity-50"
                            >
                                {t('onboarding.next')}
                            </button>
                        )}
                        {state.step===totalSteps && (
                            <button
                                type="submit"
                                disabled={submitting}
                                className="ml-auto rounded bg-primary px-4 py-2 text-sm font-medium text-white transition hover:bg-primary-dark disabled:opacity-50"
                            >
                                {submitting ? t('onboarding.creating') : t('onboarding.finish')}
                            </button>
                        )}
                    </div>
                </form>
            </section>
        </Confetti>
    );
}
