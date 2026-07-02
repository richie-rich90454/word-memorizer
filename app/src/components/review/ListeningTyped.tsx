import {useRef, useState, type FormEvent} from 'react';
import {useLocalization} from '../../hooks/useLocalization';
import type {Question} from '../../api/types';
interface ListeningTypedSchema{
    audio_url: string;
}
interface ListeningTypedProps{
    question: Question;
    onSubmit: (text: string) => void;
    disabled?: boolean;
}
function readSchema(question: Question): ListeningTypedSchema{
    return (question.render_schema as ListeningTypedSchema|null) ?? {audio_url: ''};
}
export function ListeningTyped({question, onSubmit, disabled}: ListeningTypedProps){
    const {t}=useLocalization();
    const schema=readSchema(question);
    const audioRef=useRef<HTMLAudioElement|null>(null);
    const [value, setValue]=useState('');
    const play=() => {
        void audioRef.current?.play();
    };
    const handleSubmit=(e: FormEvent) => {
        e.preventDefault();
        if(value.trim().length===0){
            return;
        }
        onSubmit(value.trim());
        setValue('');
    };
    return (
        <form onSubmit={handleSubmit} className="flex flex-col gap-4 rounded-lg border border-[var(--color-text-muted)] bg-surface p-6">
            <header className="flex items-center justify-between gap-2">
                <span className="rounded bg-primary-light px-2 py-0.5 text-xs uppercase text-primary">{question.skill}</span>
                <span className="text-xs text-[var(--color-text-muted)]">{t('review.mode.listening_typed')}</span>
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
            <label className="flex flex-col gap-1 text-sm text-[var(--color-text)]">
                <span>{question.prompt}</span>
                <input
                    type="text"
                    value={value}
                    onChange={(e) => setValue(e.target.value)}
                    autoFocus
                    autoComplete="off"
                    spellCheck={false}
                    disabled={disabled}
                    aria-label={t('review.answer_input')}
                    className="rounded border border-[var(--color-text-muted)] bg-bg px-3 py-2 text-[var(--color-text)] focus:border-primary focus:outline-none focus:ring-1 focus:ring-primary disabled:opacity-50"
                />
            </label>
            <button
                type="submit"
                disabled={disabled || value.trim().length===0}
                className="self-end rounded bg-primary px-4 py-2 text-sm font-medium text-white transition hover:bg-primary-dark disabled:cursor-not-allowed disabled:opacity-50"
            >
                {t('review.submit')}
            </button>
        </form>
    );
}
