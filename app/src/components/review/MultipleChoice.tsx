import {useState} from 'react';
import {useLocalization} from '../../hooks/useLocalization';
import type {Question} from '../../api/types';
interface MultipleChoiceSchema{
    options: string[];
}
interface MultipleChoiceProps{
    question: Question;
    onSubmit: (chosenOption: number) => void;
    disabled?: boolean;
}
function readOptions(question: Question): string[]{
    const schema=question.render_schema as MultipleChoiceSchema|null;
    return schema?.options ?? [];
}
export function MultipleChoice({question, onSubmit, disabled}: MultipleChoiceProps){
    const {t}=useLocalization();
    const options=readOptions(question);
    const [selected, setSelected]=useState<number|null>(null);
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
                <span className="text-xs text-[var(--color-text-muted)]">{t('review.mode.multiple_choice')}</span>
            </header>
            <p className="text-lg font-medium text-[var(--color-text)]">{question.prompt}</p>
            <ul className="flex flex-col gap-2" role="radiogroup" aria-label={t('review.options_label')}>
                {options.map((option, i) => (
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
