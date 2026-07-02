import {useState} from 'react';
import {useMutation, useQuery, useQueryClient} from '@tanstack/react-query';
import {createBackup, listBackups, restoreBackup} from '../../api/endpoints/backup';
import {useLocalization} from '../../hooks/useLocalization';
import type {BackupInfo} from '../../api/types';
interface BackupSettingsProps{
    profileId?: number|null;
}
function formatSize(bytes: number): string{
    if(bytes<1024){
        return `${bytes} B`;
    }
    if(bytes<1024*1024){
        return `${(bytes/1024).toFixed(1)} KB`;
    }
    return `${(bytes/(1024*1024)).toFixed(1)} MB`;
}
export function BackupSettings({profileId}: BackupSettingsProps){
    void profileId;
    const {t}=useLocalization();
    const queryClient=useQueryClient();
    const {data: backups, isLoading, error}=useQuery({
        queryKey: ['backups'],
        queryFn: () => listBackups(),
    });
    const createMutation=useMutation({
        mutationFn: () => createBackup(),
        onSuccess: () => queryClient.invalidateQueries({queryKey: ['backups']}),
    });
    const restoreMutation=useMutation({
        mutationFn: (filePath: string) => restoreBackup(filePath),
        onSuccess: () => queryClient.invalidateQueries({queryKey: ['backups']}),
    });
    const [restoreError, setRestoreError]=useState<string|null>(null);
    const handleRestore=async (filePath: string) => {
        setRestoreError(null);
        try{
            await restoreMutation.mutateAsync(filePath);
        }
        catch(e){
            setRestoreError(e instanceof Error ? e.message : String(e));
        }
    };
    return (
        <section className="flex flex-col gap-4 rounded-lg border border-[var(--color-text-muted)] bg-surface p-4">
            <h2 className="text-lg font-semibold text-[var(--color-text)]">{t('settings.backup.title')}</h2>
            <div className="flex gap-2">
                <button
                    type="button"
                    onClick={() => void createMutation.mutateAsync()}
                    disabled={createMutation.isPending}
                    className="rounded bg-primary px-4 py-2 text-sm font-medium text-white transition hover:bg-primary-dark disabled:opacity-50"
                >
                    {createMutation.isPending ? t('settings.backup.creating') : t('settings.backup.create')}
                </button>
            </div>
            {createMutation.isSuccess && (
                <p role="status" className="text-sm text-green-600">{t('settings.backup.created')}</p>
            )}
            {error && (
                <p role="alert" className="text-sm text-red-600">
                    {t('settings.backup.list_error')}: {error instanceof Error ? error.message : String(error)}
                </p>
            )}
            {restoreError && (
                <p role="alert" className="text-sm text-red-600">{restoreError}</p>
            )}
            {isLoading && <div className="h-20 animate-pulse rounded bg-primary-light/40" aria-busy="true"/>}
            {!isLoading && (backups ?? []).length===0 && (
                <p className="text-sm text-[var(--color-text-muted)]">{t('settings.backup.empty')}</p>
            )}
            {(backups ?? []).length>0 && (
                <ul className="flex flex-col gap-2" role="list">
                    {(backups as BackupInfo[]).map((backup) => (
                        <li key={backup.file_path} className="flex items-center justify-between gap-2 rounded border border-[var(--color-text-muted)] p-3">
                            <div className="flex flex-col gap-0.5">
                                <span className="text-sm font-medium text-[var(--color-text)]">{backup.file_name}</span>
                                <span className="text-xs text-[var(--color-text-muted)]">{formatSize(backup.size_bytes)}</span>
                            </div>
                            <button
                                type="button"
                                onClick={() => void handleRestore(backup.file_path)}
                                disabled={restoreMutation.isPending}
                                className="rounded border border-primary px-3 py-1 text-xs text-primary transition hover:bg-primary hover:text-white disabled:opacity-50"
                            >
                                {t('settings.backup.restore')}
                            </button>
                        </li>
                    ))}
                </ul>
            )}
        </section>
    );
}
