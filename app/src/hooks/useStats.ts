import {useQuery} from '@tanstack/react-query';
import {getAchievements, getStats} from '../api/endpoints/stats';
import type {Achievement, StatsResponse} from '../api/types';
export function useStats(profileId: number|null){
    const {data: stats, isLoading: statsLoading, error: statsError}=useQuery({
        queryKey: ['stats', profileId],
        queryFn: () => getStats(profileId as number),
        enabled: profileId!==null,
    });
    const {data: achievements, isLoading: achLoading, error: achError}=useQuery({
        queryKey: ['achievements', profileId],
        queryFn: () => getAchievements(profileId as number),
        enabled: profileId!==null,
    });
    return{
        stats: stats as StatsResponse|undefined,
        achievements: (achievements ?? []) as Achievement[],
        isLoading: statsLoading||achLoading,
        error: statsError||achError,
    };
}
