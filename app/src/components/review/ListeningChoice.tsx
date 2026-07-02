import {useRef, useState} from 'react';
import {useLocalization} from '../../hooks/useLocalization';
import type {Question} from '../../api/types';
interface ListeningChoiceSchema{
    options: string[];
    audio_url: string;
}
interface ListeningChoiceProps{
    question: Question;
    onSubmit: (chosenOption: number) => void;
    disabled?: boolean;
}
function readSchema(question: Question): ListeningChoiceSchema{
    return (question.render_schema as ListeningChoiceSchema|null) ?? {options: [], audio_url: ''};
}
export function ListeningChoice({question, onSubmit, disabled}: ListeningChoiceProps){
    const {t}=useLocalization();
    const schema=readSchema(question);
    const audioRef=useRef<HTMLAudioElement|null>(null);
    const [selected, setSelected]=useState<number|null>(null);
    const play=() => {
        void audioRef.current?.play();
    };
    const handleSubmit=() => {
        if(selected===null){
            return;
        }
        onSubmit(selected);
        setSelected(null);
    };
    return (
        <section className="flex flex-col gap-4 rounded-lg border border-[var(--color-text-muted)] bg-surface p-6">
            <header className="flex items-center justify-between gap-2">
                <span className="rounded bg-primary-light px-2 py-0.5 text-xs uppercase text-primary">{question.skill}</span>
                <span className="text-xs text-[var(--color-text-muted)]">{t('review.mode.listening_choice')}</span>
            </header>
            <div className="flex items-center gap-2">
                <button
                    type="button"
                    onClick={play}
                    disabled={disabled || !schema.audio_url}
                    aria-label={t('review.play_audio')}
                    className="rounded bg-primary px-4 py-2 text-sm font-medium text-white transition hover:bg-primary-dark disabled:opacity-50"
                >
                    {t('review.play_audio')}
                </button>
                <audio ref={audioRef} src={schema.audio_url} className="hidden"/>
            </div>
            <p className="text-lg font-medium text-[var(--color-text)]">{question.prompt}</p>
            <ul className="flex flex-col gap-2" role="radiogroup" aria-label={t('review.options_label')}>
                {schema.options.map((option, i) => (
                    <li key={i}>
                        <button
                            type="button"
                            role="radio"
                            aria-checked={selected===i}
                            disabled={disabled}
                            onClick={() => setSelected(i)}
                            className={`w-full rounded border px-3 py-2 text-left text-sm transition focus:outline-none focus:ring-1 focus:ring-primary disabled:opacity-50 ${selected===i ? 'border-primary bg-primary-light text-primary' : 'border-[var(--color-text-muted)] bg-bg text-[var(--color-text)] hover:border-primary'}`}
                        >
                            {option}
                        </button>
                    </li>
                ))}
            </ul>
            <button
                type="button"
                onClick={handleSubmit}
                disabled={disabled || selected===null}
                className="self-end rounded bg-primary px-4 py-2 text-sm font-medium text-white transition hover:bg-primary-dark disabled:cursor-not-allowed disabled:opacity-50"
            >
                {t('review.submit')}
            </button>
        </section>
    );
}
