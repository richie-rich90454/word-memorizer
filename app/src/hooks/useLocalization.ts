import {create} from 'zustand';
import {getAllStrings, listLocales} from '../api/endpoints/i18n';
import {FALLBACK_STRINGS} from '../i18n/fallback';
import type {LocaleInfo, LocalizedStrings} from '../api/types';
const DEFAULT_LOCALE='en';
interface LocalizationState{
    locale: string;
    strings: LocalizedStrings;
    locales: LocaleInfo[];
    isLoading: boolean;
    setLocale: (locale: string) => Promise<void>;
    loadStrings: () => Promise<void>;
    loadLocales: () => Promise<void>;
    t: (key: string, vars?: Record<string, string|number>) => string;
}
function mergeStrings(backend: LocalizedStrings): LocalizedStrings{
    return {...FALLBACK_STRINGS, ...backend};
}
export const useLocalizationStore=create<LocalizationState>((set, get) => ({
    locale: DEFAULT_LOCALE,
    strings: {...FALLBACK_STRINGS},
    locales: [],
    isLoading: false,
    setLocale: async (locale: string) => {
        set({locale});
        await get().loadStrings();
    },
    loadStrings: async () => {
        set({isLoading: true});
        try{
            const backend=await getAllStrings(get().locale);
            set({strings: mergeStrings(backend), isLoading: false});
        }
        catch{
            set({strings: {...FALLBACK_STRINGS}, isLoading: false});
        }
    },
    loadLocales: async () => {
        try{
            const locales=await listLocales();
            set({locales});
        }
        catch{
            // locales unavailable in dev; keep empty list
        }
    },
    t: (key, vars) => {
        let value=get().strings[key] ?? key;
        if(vars){
            for(const [k, v] of Object.entries(vars)){
                value=value.replace(`{$${k}}`, String(v));
            }
        }
        return value;
    },
}));
export function useLocalization(){
    const {locale, strings, locales, isLoading, setLocale, loadStrings, loadLocales, t}=useLocalizationStore();
    return{locale, strings, locales, isLoading, setLocale, loadStrings, loadLocales, t};
}
