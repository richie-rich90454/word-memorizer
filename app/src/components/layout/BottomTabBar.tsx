import {NavLink} from 'react-router-dom';
import {useLocalization} from '../../hooks/useLocalization';
const NAV_ITEMS=[
    {to: '/decks', key: 'nav.decks'},
    {to: '/review', key: 'nav.review'},
    {to: '/stats', key: 'nav.stats'},
    {to: '/settings', key: 'nav.settings'}
] as const;
export function BottomTabBar(){
    const {t}=useLocalization();
    return (
        <nav
            aria-label={t('nav.main')}
            className="fixed bottom-0 left-0 right-0 z-40 flex border-t border-[var(--color-text-muted)] bg-surface md:hidden"
        >
            {NAV_ITEMS.map((item) => (
                <NavLink
                    key={item.to}
                    to={item.to}
                    aria-label={t(item.key)}
                    className={({isActive}) =>
                        `flex-1 py-3 text-center text-sm ${isActive ? 'bg-primary text-white' : 'text-[var(--color-text-muted)]'}`
                    }
                >
                    {t(item.key)}
                </NavLink>
            ))}
        </nav>
    );
}
