import {invoke as tauriInvoke} from '@tauri-apps/api/core';
export interface ApiClient{
    invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T>;
}
export const api: ApiClient={
    invoke: <T>(cmd: string, args?: Record<string, unknown>) => tauriInvoke<T>(cmd, args ?? {}),
};
