import {usePlugins} from '../../hooks/usePlugins';
import {useLocalization} from '../../hooks/useLocalization';
interface PluginSettingsProps{
    profileId?: number|null;
}
export function PluginSettings({profileId}: PluginSettingsProps){
    void profileId;
    const {t}=useLocalization();
    const {plugins, enablePlugin, disablePlugin, reloadPlugin, isLoading, error}=usePlugins();
    return (
        <section className="flex flex-col gap-4 rounded-lg border border-[var(--color-text-muted)] bg-surface p-4">
            <h2 className="text-lg font-semibold text-[var(--color-text)]">{t('settings.plugins.title')}</h2>
            {isLoading && <div className="h-20 animate-pulse rounded bg-primary-light/40" aria-busy="true"/>}
            {error && (
                <p role="alert" className="text-sm text-red-600">
                    {t('settings.plugins.error')}: {error instanceof Error ? error.message : String(error)}
                </p>
            )}
            {!isLoading && plugins.length===0 && (
                <p className="text-sm text-[var(--color-text-muted)]">{t('settings.plugins.empty')}</p>
            )}
            {plugins.length>0 && (
                <ul className="flex flex-col gap-2" role="list">
                    {plugins.map((plugin) => (
                        <li key={plugin.id} className="flex flex-col gap-2 rounded border border-[var(--color-text-muted)] p-3">
                            <div className="flex items-start justify-between gap-2">
                                <div className="flex flex-col gap-0.5">
                                    <div className="flex items-center gap-2">
                                        <span className="font-semibold text-[var(--color-text)]">{plugin.name}</span>
                                        <span className="rounded bg-primary-light px-2 py-0.5 text-xs text-primary">v{plugin.version}</span>
                                        {plugin.is_loaded && (
                                            <span className="rounded bg-green-100 px-2 py-0.5 text-xs text-green-700">{t('settings.plugins.loaded')}</span>
                                        )}
                                    </div>
                                    <p className="text-xs text-[var(--color-text-muted)]">{plugin.description}</p>
                                    <p className="text-xs text-[var(--color-text-muted)]">{t('settings.plugins.author', {name: plugin.author})}</p>
                                </div>
                                <div className="flex gap-1">
                                    {plugin.is_loaded ? (
                                        <button
                                            type="button"
                                            onClick={() => void disablePlugin(plugin.id)}
                                            className="rounded border border-red-500 px-2 py-1 text-xs text-red-600 transition hover:bg-red-500 hover:text-white"
                                        >
                                            {t('settings.plugins.disable')}
                                        </button>
                                    ) : (
                                        <button
                                            type="button"
                                            onClick={() => void enablePlugin(plugin.id)}
                                            className="rounded border border-green-500 px-2 py-1 text-xs text-green-600 transition hover:bg-green-500 hover:text-white"
                                        >
                                            {t('settings.plugins.enable')}
                                        </button>
                                    )}
                                    <button
                                        type="button"
                                        onClick={() => void reloadPlugin(plugin.id)}
                                        className="rounded border border-primary px-2 py-1 text-xs text-primary transition hover:bg-primary hover:text-white"
                                    >
                                        {t('settings.plugins.reload')}
                                    </button>
                                </div>
                            </div>
                        </li>
                    ))}
                </ul>
            )}
        </section>
    );
}
