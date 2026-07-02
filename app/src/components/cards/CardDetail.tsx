import type {ReactNode} from 'react';
import {useLocalization} from '../../hooks/useLocalization';
import type {Card, PartOfSpeech} from '../../api/types';
function formatPartOfSpeech(pos: PartOfSpeech): string{
    if(typeof pos==='string'){
        return pos;
    }
    return `Other: ${pos.Other}`;
}
interface SectionProps{
    title: string;
    children: ReactNode;
}
function Section({title, children}: SectionProps){
    return (
        <section className="flex flex-col gap-1">
            <h3 className="text-sm font-semibold uppercase tracking-wide text-[var(--color-text-muted)]">{title}</h3>
            <div className="text-[var(--color-text)]">{children}</div>
        </section>
    );
}
interface CardDetailProps{
    card: Card;
}
export function CardDetail({card}: CardDetailProps){
    const {t}=useLocalization();
    const {data}=card;
    const pronunciation=data.pronunciation;
    return (
        <article className="flex flex-col gap-4 rounded-lg border border-[var(--color-text-muted)] bg-surface p-5">
            <header className="flex flex-wrap items-baseline justify-between gap-2">
                <h2 className="text-2xl font-bold text-[var(--color-text)]">{data.spelling}</h2>
                {data.frequency!==null && (
                    <span className="rounded bg-primary-light px-2 py-0.5 text-xs text-primary">
                        {t('card.detail.frequency', {value: data.frequency})}
                    </span>
                )}
            </header>
            <Section title={t('card.detail.pronunciation')}>
                {pronunciation && pronunciation.ipa
                    ? <code className="font-mono">{pronunciation.ipa}</code>
                    : <span className="text-[var(--color-text-muted)]">{t('card.detail.no_pronunciation')}</span>}
            </Section>
            <Section title={t('card.detail.definitions')}>
                {data.pos_entries.length===0
                    ? <span className="text-[var(--color-text-muted)]">{t('card.detail.no_definitions')}</span>
                    : (
                        <ul className="flex flex-col gap-2" role="list">
                            {data.pos_entries.map((entry, i) => (
                                <li key={i} className="flex flex-col gap-1">
                                    <div className="text-xs font-semibold uppercase text-primary">{formatPartOfSpeech(entry.pos)}</div>
                                    <ul className="flex flex-col gap-1 pl-3" role="list">
                                        {entry.definitions.map((def, j) => (
                                            <li key={j} className="text-sm">
                                                <span>{def.text}</span>
                                                {def.example && (
                                                    <span className="ml-2 text-[var(--color-text-muted)]">— {def.example}</span>
                                                )}
                                            </li>
                                        ))}
                                    </ul>
                                </li>
                            ))}
                        </ul>
                    )}
            </Section>
            <Section title={t('card.detail.examples')}>
                {data.examples.length===0
                    ? <span className="text-[var(--color-text-muted)]">{t('card.detail.no_examples')}</span>
                    : (
                        <ul className="flex flex-col gap-1" role="list">
                            {data.examples.map((ex, i) => (
                                <li key={i} className="text-sm">
                                    <span>{ex.sentence}</span>
                                    {ex.translation && (
                                        <span className="ml-2 text-[var(--color-text-muted)]">— {ex.translation}</span>
                                    )}
                                </li>
                            ))}
                        </ul>
                    )}
            </Section>
            <Section title={t('card.detail.synonyms')}>
                {data.synonyms.length===0
                    ? <span className="text-[var(--color-text-muted)]">{t('card.detail.no_synonyms')}</span>
                    : (
                        <ul className="flex flex-wrap gap-2" role="list">
                            {data.synonyms.map((s, i) => (
                                <li key={i} className="rounded bg-primary-light px-2 py-0.5 text-xs text-primary">{s}</li>
                            ))}
                        </ul>
                    )}
            </Section>
            <Section title={t('card.detail.antonyms')}>
                {data.antonyms.length===0
                    ? <span className="text-[var(--color-text-muted)]">{t('card.detail.no_antonyms')}</span>
                    : (
                        <ul className="flex flex-wrap gap-2" role="list">
                            {data.antonyms.map((a, i) => (
                                <li key={i} className="rounded bg-red-100 px-2 py-0.5 text-xs text-red-700">{a}</li>
                            ))}
                        </ul>
                    )}
            </Section>
            <Section title={t('card.detail.etymology')}>
                {data.etymology
                    ? <p className="text-sm">{data.etymology}</p>
                    : <span className="text-[var(--color-text-muted)]">{t('card.detail.no_etymology')}</span>}
            </Section>
            <Section title={t('card.detail.morphology')}>
                {data.morphology
                    ? (
                        <dl className="grid grid-cols-2 gap-1 text-sm">
                            {data.morphology.prefix && (<><dt className="font-semibold">prefix</dt><dd>{data.morphology.prefix}</dd></>)}
                            {data.morphology.root && (<><dt className="font-semibold">root</dt><dd>{data.morphology.root}</dd></>)}
                            {data.morphology.suffix && (<><dt className="font-semibold">suffix</dt><dd>{data.morphology.suffix}</dd></>)}
                            {data.morphology.components.length>0 && (
                                <>
                                    <dt className="font-semibold">components</dt>
                                    <dd>{data.morphology.components.join(', ')}</dd>
                                </>
                            )}
                        </dl>
                    )
                    : <span className="text-[var(--color-text-muted)]">{t('card.detail.no_morphology')}</span>}
            </Section>
            <Section title={t('card.detail.tags')}>
                {data.tags.length===0
                    ? <span className="text-[var(--color-text-muted)]">{t('card.detail.no_tags')}</span>
                    : (
                        <ul className="flex flex-wrap gap-2" role="list">
                            {data.tags.map((tag, i) => (
                                <li key={i} className="rounded bg-primary-light px-2 py-0.5 text-xs text-primary">{tag}</li>
                            ))}
                        </ul>
                    )}
            </Section>
            {(card.audio_urls.length>0 || card.image_urls.length>0) && (
                <Section title={t('card.detail.media')}>
                    <div className="flex flex-col gap-2 text-sm">
                        {card.audio_urls.length>0 && (
                            <div>
                                <div className="font-semibold text-[var(--color-text-muted)]">{t('card.detail.audio_count', {count: card.audio_urls.length})}</div>
                                <ul className="pl-3" role="list">
                                    {card.audio_urls.map((url, i) => (
                                        <li key={i} className="truncate"><a href={url} className="text-primary hover:underline">{url}</a></li>
                                    ))}
                                </ul>
                            </div>
                        )}
                        {card.image_urls.length>0 && (
                            <div>
                                <div className="font-semibold text-[var(--color-text-muted)]">{t('card.detail.image_count', {count: card.image_urls.length})}</div>
                                <ul className="pl-3" role="list">
                                    {card.image_urls.map((url, i) => (
                                        <li key={i} className="truncate"><a href={url} className="text-primary hover:underline">{url}</a></li>
                                    ))}
                                </ul>
                            </div>
                        )}
                    </div>
                </Section>
            )}
        </article>
    );
}
