import {useState, type FormEvent} from 'react';
import {useLocalization} from '../../hooks/useLocalization';
import type {Question} from '../../api/types';
interface TypedInputProps{
    question: Question;
    onSubmit: (text: string) => void;
    disabled?: boolean;
}
export function TypedInput({question, onSubmit, disabled}: TypedInputProps){
    const {t}=useLocalization();
    const [value, setValue]=useState('');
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
                <span className="text-xs text-[var(--color-text-muted)]">{t('review.mode.typed')}</span>
            </header>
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
