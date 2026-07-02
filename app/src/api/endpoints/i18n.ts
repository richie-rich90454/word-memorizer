import {api} from '../client';
import type {LocaleInfo, LocalizedStrings} from '../types';
export function getAllStrings(locale: string): Promise<LocalizedStrings>{
    return api.invoke<LocalizedStrings>('get_all_strings', {locale});
}
export function listLocales(): Promise<LocaleInfo[]>{
    return api.invoke<LocaleInfo[]>('list_locales');
}
