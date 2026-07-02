import {create} from 'zustand';
import {createJSONStorage, persist} from 'zustand/middleware';
export type Theme='light'|'dark';
export interface UiState{
    theme: Theme;
    highContrast: boolean;
    fontSize: number;
    setTheme: (theme: Theme) => void;
    toggleTheme: () => void;
    setHighContrast: (value: boolean) => void;
    setFontSize: (size: number) => void;
}
export const useUiStore=create<UiState>()(
    persist(
        (set, get) => ({
            theme: 'light',
            highContrast: false,
            fontSize: 16,
            setTheme: (theme) => set({theme}),
            toggleTheme: () => set({theme: get().theme==='light' ? 'dark' : 'light'}),
            setHighContrast: (highContrast) => set({highContrast}),
            setFontSize: (fontSize) => set({fontSize}),
        }),
        {
            name: 'word-memorizer-ui',
            storage: createJSONStorage(() => localStorage),
        }
    )
);
