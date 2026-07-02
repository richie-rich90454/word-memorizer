import {api} from '../client';
import type {Achievement, ReviewRecord, StatsResponse} from '../types';
export function getStats(profileId: number): Promise<StatsResponse>{
    return api.invoke<StatsResponse>('get_stats', {profileId: String(profileId)});
}
export function getReviewHistory(profileId: number, days: number): Promise<ReviewRecord[]>{
    return api.invoke<ReviewRecord[]>('get_review_history', {profileId: String(profileId), days});
}
export function getAchievements(profileId: number): Promise<Achievement[]>{
    return api.invoke<Achievement[]>('get_achievements', {profileId: String(profileId)});
}
