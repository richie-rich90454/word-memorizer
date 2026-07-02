import {useEffect} from 'react';
import {Outlet} from 'react-router-dom';
import {useUiStore} from '../../stores/uiStore';
import {useLocalization} from '../../hooks/useLocalization';
import {Sidebar} from './Sidebar';
import {BottomTabBar} from './BottomTabBar';
export function AppShell(){
    const {theme, highContrast, fontSize}=useUiStore();
    const {loadStrings, loadLocales, t}=useLocalization();
    useEffect(() => {
        void loadLocales();
        void loadStrings();
    }, [loadLocales, loadStrings]);
    return (
        <div
            data-theme={theme}
            data-contrast={highContrast ? 'high' : 'normal'}
            className="min-h-screen bg-bg font-sans text-[var(--color-text)]"
            style={{fontSize: `${fontSize}px`}}
        >
            <a
                href="#main-content"
                className="sr-only focus:not-sr-only focus:absolute focus:left-2 focus:top-2 focus:z-50 focus:bg-primary focus:px-3 focus:py-1 focus:text-white"
            >
                {t('common.skip')}
            </a>
            <div className="flex min-h-screen">
                <Sidebar/>
                <main id="main-content" className="flex-1 overflow-y-auto pb-16 md:pb-0">
                    <Outlet/>
                </main>
            </div>
            <BottomTabBar/>
        </div>
    );
}
