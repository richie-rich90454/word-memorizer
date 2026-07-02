import {useState, type ReactNode} from 'react';
import {HashRouter, Navigate, Route, Routes} from 'react-router-dom';
import {QueryClient, QueryClientProvider} from '@tanstack/react-query';
import {AppShell} from './components/layout/AppShell';
import {OnboardingWizard} from './components/onboarding/OnboardingWizard';
import {DecksPage} from './pages/DecksPage';
import {ReviewPage} from './pages/ReviewPage';
import {StatsDashboard} from './components/stats/StatsDashboard';
import {SettingsPage} from './components/settings/SettingsPage';
import {useProfiles} from './hooks/useProfiles';
const queryClient=new QueryClient({
    defaultOptions: {
        queries: {
            retry: 1,
            refetchOnWindowFocus: false,
            staleTime: 30_000,
        },
    },
});
interface ProfileGateProps{
    children: (profileId: number) => ReactNode;
    onRequireOnboarding?: () => void;
}
function ProfileGate({children}: ProfileGateProps){
    const {profiles, isLoading, error}=useProfiles();
    if(isLoading){
        return (
            <div className="flex items-center justify-center p-8 text-[var(--color-text-muted)]" aria-busy="true">
                Loading…
            </div>
        );
    }
    if(error){
        return (
            <section role="alert" className="m-4 rounded-lg border border-red-500 bg-red-50 p-4 text-red-700">
                Failed to load profiles: {error instanceof Error ? error.message : String(error)}
            </section>
        );
    }
    if(profiles.length===0){
        return <OnboardingWizard/>;
    }
    return <>{children(profiles[0].id)}</>;
}
function RoutedApp(){
    return (
        <Routes>
            <Route element={<AppShell/>}>
                <Route path="/" element={<Navigate to="/decks" replace/>}/>
                <Route path="/decks" element={<ProfileGate>{(profileId) => <DecksPage profileId={profileId}/>}</ProfileGate>}/>
                <Route path="/review" element={<ProfileGate>{(profileId) => <ReviewPage profileId={profileId}/>}</ProfileGate>}/>
                <Route path="/stats" element={<ProfileGate>{(profileId) => <StatsDashboard profileId={profileId}/>}</ProfileGate>}/>
                <Route path="/settings" element={<ProfileGate>{(profileId) => <SettingsPage profileId={profileId}/>}</ProfileGate>}/>
                <Route path="*" element={<Navigate to="/decks" replace/>}/>
            </Route>
        </Routes>
    );
}
export default function App(){
    const [client]=useState(() => queryClient);
    return (
        <QueryClientProvider client={client}>
            <HashRouter>
                <RoutedApp/>
            </HashRouter>
        </QueryClientProvider>
    );
}
