import {useQuery} from '@tanstack/react-query';
import {getReviewHistory} from '../../api/endpoints/stats';
import {useLocalization} from '../../hooks/useLocalization';
import type {ReviewRecord} from '../../api/types';
interface ProgressChartProps{
    profileId: number;
    days?: number;
}
interface DayBucket{
    date: string;
    count: number;
}
function bucketByDay(records: ReviewRecord[], days: number): DayBucket[]{
    const today=new Date();
    const buckets: DayBucket[]=[];
    for(let i=days-1; i>=0; i--){
        const d=new Date(today);
        d.setDate(today.getDate()-i);
        const dateKey=d.toISOString().slice(0, 10);
        buckets.push({date: dateKey, count: 0});
    }
    const map=new Map<string, number>(buckets.map((b) => [b.date, 0]));
    for(const record of records){
        const day=record.reviewed_at.slice(0, 10);
        if(map.has(day)){
            map.set(day, (map.get(day) ?? 0)+1);
        }
    }
    return buckets.map((b) => ({...b, count: map.get(b.date) ?? 0}));
}
export function ProgressChart({profileId, days=14}: ProgressChartProps){
    const {t}=useLocalization();
    const {data, isLoading, error}=useQuery({
        queryKey: ['review-history', profileId, days],
        queryFn: () => getReviewHistory(profileId, days),
        enabled: profileId!==null,
    });
    if(isLoading){
        return <div className="h-40 animate-pulse rounded-lg bg-primary-light/40" aria-busy="true"/>;
    }
    if(error){
        return <section role="alert" className="rounded border border-red-500 bg-red-50 p-3 text-sm text-red-700">{t('stats.history_error')}</section>;
    }
    const buckets=bucketByDay(data ?? [], days);
    const maxCount=Math.max(1, ...buckets.map((b) => b.count));
    return (
        <section aria-label={t('stats.progress_chart')} className="flex flex-col gap-2 rounded-lg border border-[var(--color-text-muted)] bg-surface p-4">
            <h2 className="text-sm font-semibold uppercase tracking-wide text-[var(--color-text-muted)]">{t('stats.progress_chart')}</h2>
            <div className="flex h-40 items-end gap-1" role="img" aria-label={t('stats.progress_chart')}>
                {buckets.map((b) => (
                    <div key={b.date} className="flex flex-1 flex-col items-center gap-1">
                        <div
                            className="w-full rounded-t bg-primary transition-all"
                            style={{height: `${(b.count/maxCount)*100}%`, minHeight: b.count>0 ? '4px' : '0'}}
                            title={`${b.date}: ${b.count}`}
                        />
                        <span className="text-[10px] text-[var(--color-text-muted)]">{b.date.slice(5)}</span>
                    </div>
                ))}
            </div>
        </section>
    );
}
