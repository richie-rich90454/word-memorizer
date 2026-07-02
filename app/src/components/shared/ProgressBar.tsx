interface ProgressBarProps{
    value: number;
    max?: number;
    label?: string;
    className?: string;
}
export function ProgressBar({value, max=100, label, className=''}: ProgressBarProps){
    const clamped=Math.min(max, Math.max(0, value));
    const percent=max>0 ? (clamped/max)*100 : 0;
    return (
        <div
            role="progressbar"
            aria-valuenow={clamped}
            aria-valuemin={0}
            aria-valuemax={max}
            aria-label={label}
            className={`h-1.5 w-full overflow-hidden rounded bg-primary-light ${className}`}
        >
            <div
                className="h-full bg-primary transition-all"
                style={{width: `${percent}%`}}
            />
        </div>
    );
}
