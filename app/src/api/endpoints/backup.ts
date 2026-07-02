import {api} from '../client';
import type {BackupInfo} from '../types';
export function createBackup(): Promise<string>{
    return api.invoke<string>('create_backup');
}
export function listBackups(): Promise<BackupInfo[]>{
    return api.invoke<BackupInfo[]>('list_backups');
}
export function restoreBackup(filePath: string): Promise<void>{
    return api.invoke<void>('restore_backup', {filePath});
}
