import {api} from '../client';
import type {Profile} from '../types';
export function createProfile(name: string, nativeLang: string, targetLang: string): Promise<Profile>{
    return api.invoke<Profile>('create_profile', {name, nativeLang, targetLang});
}
export function listProfiles(): Promise<Profile[]>{
    return api.invoke<Profile[]>('list_profiles');
}
export function getProfile(id: number): Promise<Profile|null>{
    return api.invoke<Profile|null>('get_profile', {id: String(id)});
}
export function updateProfile(id: number, name: string): Promise<void>{
    return api.invoke<void>('update_profile', {id: String(id), name});
}
export function deleteProfile(id: number): Promise<void>{
    return api.invoke<void>('delete_profile', {id: String(id)});
}
