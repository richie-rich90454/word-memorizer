import {useState, type FormEvent} from 'react';
import * as Dialog from '@radix-ui/react-dialog';
import {useLocalization} from '../../hooks/useLocalization';
import type {Card, WordEntry, Definition, ExampleSentence} from '../../api/types';
interface CardEditorModalProps{
    open: boolean;
    onOpenChange: (open: boolean) => void;
    initialCard?: Card|null;
    onSubmit: (spelling: string, data: WordEntry) => Promise<void>|void;
    onAutoLookup?: (spelling: string) => Promise<void>|void;
}
function emptyWordEntry(spelling: string): WordEntry{
    return {
        spelling,
        pronunciation: null,
        pos_entries: [],
        examples: [],
        synonyms: [],
        antonyms: [],
        frequency: null,
        etymology: null,
        morphology: null,
        tags: [],
        extensions: {},
    };
}
export function CardEditorModal({open, onOpenChange, initialCard, onSubmit, onAutoLookup}: CardEditorModalProps){
    const {t}=useLocalization();
    const isEdit=Boolean(initialCard);
    const [spelling, setSpelling]=useState(initialCard?.spelling ?? '');
    const [definition, setDefinition]=useState('');
    const [example, setExample]=useState('');
    const [tags, setTags]=useState(initialCard?.data.tags.join(', ') ?? '');
    const [submitting, setSubmitting]=useState(false);
    const [lookingUp, setLookingUp]=useState(false);
    const handleOpenChange=(next: boolean) => {
        if(next){
            setSpelling(initialCard?.spelling ?? '');
            setDefinition('');
            setExample('');
            setTags(initialCard?.data.tags.join(', ') ?? '');
        }
        onOpenChange(next);
    };
    const buildWordEntry=(): WordEntry => {
        const base: WordEntry=initialCard?.data ?? emptyWordEntry(spelling);
        const definitions: Definition[]=definition.trim().length>0
            ? [...base.pos_entries.length>0 ? base.pos_entries[0].definitions : [], {text: definition.trim(), example: example.trim().length>0 ? example.trim() : null, synonyms: [], source: null}]
            : (base.pos_entries[0]?.definitions ?? []);
        const examples: ExampleSentence[]=example.trim().length>0
            ? [...base.examples, {sentence: example.trim(), translation: null}]
            : base.examples;
        const tagList=tags.split(',').map((tag) => tag.trim()).filter((tag) => tag.length>0);
        return {
            ...base,
            spelling,
            pos_entries: definitions.length>0
                ? [{pos: {Other: 'Unknown'}, definitions}]
                : base.pos_entries,
            examples,
            tags: tagList,
        };
    };
    const handleSubmit=async (e: FormEvent) => {
        e.preventDefault();
        if(spelling.trim().length===0){
            return;
        }
        setSubmitting(true);
        try{
            await onSubmit(spelling.trim(), buildWordEntry());
            onOpenChange(false);
        }
        finally{
            setSubmitting(false);
        }
    };
    const handleAutoLookup=async () => {
        if(spelling.trim().length===0 || !onAutoLookup){
            return;
        }
        setLookingUp(true);
        try{
            await onAutoLookup(spelling.trim());
        }
        finally{
            setLookingUp(false);
        }
    };
    return (
        <Dialog.Root open={open} onOpenChange={handleOpenChange}>
            <Dialog.Portal>
                <Dialog.Overlay className="fixed inset-0 z-40 bg-black/40 data-[state=open]:animate-in data-[state=open]:fade-in"/>
                <Dialog.Content
                    aria-describedby={undefined}
                    className="fixed left-1/2 top-1/2 z-50 w-[92vw] max-w-md -translate-x-1/2 -translate-y-1/2 rounded-lg bg-surface p-6 shadow-xl focus:outline-none"
                >
                    <Dialog.Title className="mb-4 text-lg font-semibold text-[var(--color-text)]">
                        {isEdit ? t('card.editor.edit_title') : t('card.editor.title')}
                    </Dialog.Title>
                    <form onSubmit={handleSubmit} className="flex flex-col gap-3">
                        <label className="flex flex-col gap-1 text-sm text-[var(--color-text)]">
                            <span>{t('card.editor.spelling')}</span>
                            <input
                                type="text"
                                value={spelling}
                                onChange={(e) => setSpelling(e.target.value)}
                                autoFocus
                                required
                                className="rounded border border-[var(--color-text-muted)] bg-bg px-3 py-2 text-[var(--color-text)] focus:border-primary focus:outline-none focus:ring-1 focus:ring-primary"
                            />
                        </label>
                        {onAutoLookup && (
                            <button
                                type="button"
                                onClick={handleAutoLookup}
                                disabled={lookingUp || spelling.trim().length===0}
                                className="self-start rounded border border-primary px-3 py-1 text-sm text-primary transition hover:bg-primary-light disabled:cursor-not-allowed disabled:opacity-50"
                            >
                                {lookingUp ? t('card.editor.looking_up') : t('card.editor.auto_lookup')}
                            </button>
                        )}
                        <label className="flex flex-col gap-1 text-sm text-[var(--color-text)]">
                            <span>{t('card.editor.definition')}</span>
                            <textarea
                                value={definition}
                                onChange={(e) => setDefinition(e.target.value)}
                                rows={3}
                                className="rounded border border-[var(--color-text-muted)] bg-bg px-3 py-2 text-[var(--color-text)] focus:border-primary focus:outline-none focus:ring-1 focus:ring-primary"
                            />
                        </label>
                        <label className="flex flex-col gap-1 text-sm text-[var(--color-text)]">
                            <span>{t('card.editor.example')}</span>
                            <textarea
                                value={example}
                                onChange={(e) => setExample(e.target.value)}
                                rows={2}
                                className="rounded border border-[var(--color-text-muted)] bg-bg px-3 py-2 text-[var(--color-text)] focus:border-primary focus:outline-none focus:ring-1 focus:ring-primary"
                            />
                        </label>
                        <label className="flex flex-col gap-1 text-sm text-[var(--color-text)]">
                            <span>{t('card.editor.tags')}</span>
                            <input
                                type="text"
                                value={tags}
                                onChange={(e) => setTags(e.target.value)}
                                placeholder={t('card.editor.tags_placeholder')}
                                className="rounded border border-[var(--color-text-muted)] bg-bg px-3 py-2 text-[var(--color-text)] focus:border-primary focus:outline-none focus:ring-1 focus:ring-primary"
                            />
                        </label>
                        <div className="mt-2 flex justify-end gap-2">
                            <Dialog.Close asChild>
                                <button
                                    type="button"
                                    className="rounded px-3 py-1.5 text-sm text-[var(--color-text-muted)] hover:bg-primary-light"
                                >
                                    {t('card.editor.cancel')}
                                </button>
                            </Dialog.Close>
                            <button
                                type="submit"
                                disabled={submitting || spelling.trim().length===0}
                                className="rounded bg-primary px-3 py-1.5 text-sm font-medium text-white transition hover:bg-primary-dark disabled:cursor-not-allowed disabled:opacity-50"
                            >
                                {submitting ? t('card.editor.saving') : t('card.editor.save')}
                            </button>
                        </div>
                    </form>
                    <Dialog.Close
                        aria-label={t('card.editor.close')}
                        className="absolute right-3 top-3 rounded p-1 text-[var(--color-text-muted)] hover:bg-primary-light"
                    >
                        ✕
                    </Dialog.Close>
                </Dialog.Content>
            </Dialog.Portal>
        </Dialog.Root>
    );
}
