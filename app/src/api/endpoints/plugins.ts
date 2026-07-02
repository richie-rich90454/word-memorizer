import {api} from '../client';
import type {PluginInfo} from '../types';
export function listPlugins(): Promise<PluginInfo[]>{
    return api.invoke<PluginInfo[]>('list_plugins');
}
export function enablePlugin(id: string): Promise<void>{
    return api.invoke<void>('enable_plugin', {id});
}
export function disablePlugin(id: string): Promise<void>{
    return api.invoke<void>('disable_plugin', {id});
}
export function reloadPlugin(id: string): Promise<void>{
    return api.invoke<void>('reload_plugin', {id});
}
