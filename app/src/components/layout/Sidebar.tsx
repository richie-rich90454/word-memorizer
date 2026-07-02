import {NavLink} from 'react-router-dom';
import {useLocalization} from '../../hooks/useLocalization';
const NAV_ITEMS=[
    {to: '/decks', key: 'nav.decks'},
    {to: '/review', key: 'nav.review'},
    {to: '/stats', key: 'nav.stats'},
    {to: '/settings', key: 'nav.settings'}
] as const;
export function Sidebar(){
    const {t}=useLocalization();
    return (
        <nav
            aria-label={t('nav.main')}
            className="hidden w-60 flex-col border-r border-[var(--color-text-muted)] bg-surface md:flex"
        >
            <div className="px-4 py-6 text-xl font-bold text-primary">{t('app.title')}</div>
            <ul className="flex flex-col gap-1 px-2">
                {NAV_ITEMS.map((item) => (
                    <li key={item.to}>
                        <NavLink
                            to={item.to}
                            aria-label={t(item.key)}
                            className={({isActive}) =>
                                `block rounded px-3 py-2 ${isActive ? 'bg-primary text-white' : 'hover:bg-primary-light'}`
                            }
                        >
                            {t(item.key)}
                        </NavLink>
                    </li>
                ))}
            </ul>
        </nav>
    );
}
