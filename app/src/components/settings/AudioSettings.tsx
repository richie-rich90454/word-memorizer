import {useEffect, useRef, useState} from 'react';
import {useTts} from '../../hooks/useTts';
import {useLocalization} from '../../hooks/useLocalization';
interface AudioSettingsProps{
    profileId?: number|null;
}
const SPEEDS=[0.75, 1, 1.25, 1.5, 2];
const PITCHES=[0.5, 0.75, 1, 1.25, 1.5];
export function AudioSettings({profileId}: AudioSettingsProps){
    void profileId;
    const {t}=useLocalization();
    const {voices, ttsHealth, synthesize}=useTts();
    const [voiceId, setVoiceId]=useState('');
    const [speed, setSpeed]=useState(1);
    const [pitch, setPitch]=useState(1);
    const [previewing, setPreviewing]=useState(false);
    const [previewError, setPreviewError]=useState<string|null>(null);
    const audioRef=useRef<HTMLAudioElement|null>(null);
    useEffect(() => {
        if(!voiceId && voices.length>0){
            setVoiceId(voices[0].id);
        }
    }, [voices, voiceId]);
    const handlePreview=async () => {
        if(!voiceId){
            return;
        }
        setPreviewing(true);
        setPreviewError(null);
        try{
            const result=await synthesize(t('settings.audio.preview_text'), voiceId);
            const bytes=new Uint8Array(result.audio_bytes);
            const blob=new Blob([bytes], {type: result.mime_type});
            const url=URL.createObjectURL(blob);
            if(audioRef.current){
                audioRef.current.src=url;
                await audioRef.current.play();
            }
        }
        catch(e){
            setPreviewError(e instanceof Error ? e.message : String(e));
        }
        finally{
            setPreviewing(false);
        }
    };
    return (
        <section className="flex flex-col gap-4 rounded-lg border border-[var(--color-text-muted)] bg-surface p-4">
            <h2 className="text-lg font-semibold text-[var(--color-text)]">{t('settings.audio.title')}</h2>
            <dl className="grid grid-cols-2 gap-2 text-sm">
                <dt className="font-semibold text-[var(--color-text-muted)]">{t('settings.audio.status')}</dt>
                <dd className={ttsHealth?.daemon_running ? 'text-green-600' : 'text-red-600'}>
                    {ttsHealth?.daemon_running ? t('settings.audio.online') : t('settings.audio.offline')}
                </dd>
                <dt className="font-semibold text-[var(--color-text-muted)]">{t('settings.audio.engine')}</dt>
                <dd className="text-[var(--color-text)]">{ttsHealth?.engine_id ?? '—'}</dd>
            </dl>
            <label className="flex flex-col gap-1 text-sm text-[var(--color-text)]">
                <span>{t('settings.audio.voice')}</span>
                <select
                    value={voiceId}
                    onChange={(e) => setVoiceId(e.target.value)}
                    className="rounded border border-[var(--color-text-muted)] bg-bg px-3 py-2 text-[var(--color-text)] focus:border-primary focus:outline-none focus:ring-1 focus:ring-primary"
                >
                    {voices.length===0 ? (
                        <option value="">{t('settings.audio.no_voices')}</option>
                    ) : (
                        voices.map((v) => (
                            <option key={v.id} value={v.id}>{v.display_name} ({v.language})</option>
                        ))
                    )}
                </select>
            </label>
            <fieldset className="flex flex-col gap-2">
                <legend className="text-sm text-[var(--color-text)]">{t('settings.audio.speed')}</legend>
                <div className="flex gap-2">
                    {SPEEDS.map((s) => (
                        <label key={s} className="flex items-center gap-1 text-sm text-[var(--color-text)]">
                            <input
                                type="radio"
                                name="speed"
                                value={s}
                                checked={speed===s}
                                onChange={() => setSpeed(s)}
                            />
                            <span>{s}×</span>
                        </label>
                    ))}
                </div>
            </fieldset>
            <fieldset className="flex flex-col gap-2">
                <legend className="text-sm text-[var(--color-text)]">{t('settings.audio.pitch')}</legend>
                <div className="flex gap-2">
                    {PITCHES.map((p) => (
                        <label key={p} className="flex items-center gap-1 text-sm text-[var(--color-text)]">
                            <input
                                type="radio"
                                name="pitch"
                                value={p}
                                checked={pitch===p}
                                onChange={() => setPitch(p)}
                            />
                            <span>{p}</span>
                        </label>
                    ))}
                </div>
            </fieldset>
            <button
                type="button"
                onClick={handlePreview}
                disabled={previewing || !voiceId}
                className="self-start rounded bg-primary px-4 py-2 text-sm font-medium text-white transition hover:bg-primary-dark disabled:opacity-50"
            >
                {previewing ? t('settings.audio.previewing') : t('settings.audio.preview')}
            </button>
            {previewError && (
                <p role="alert" className="text-sm text-red-600">{previewError}</p>
            )}
            <audio ref={audioRef} className="hidden"/>
        </section>
    );
}
