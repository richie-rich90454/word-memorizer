import {useRef, useState, type ReactNode} from 'react';
import {useLocalization} from '../../hooks/useLocalization';
interface ResizablePanelProps{
    children: ReactNode;
    initialWidth?: number;
    minWidth?: number;
    maxWidth?: number;
    className?: string;
}
export function ResizablePanel({children, initialWidth=320, minWidth=200, maxWidth=600, className=''}: ResizablePanelProps){
    const {t}=useLocalization();
    const [width, setWidth]=useState(initialWidth);
    const startX=useRef(0);
    const startWidth=useRef(initialWidth);
    const onPointerMove=(e: PointerEvent) => {
        const delta=e.clientX-startX.current;
        const next=Math.min(maxWidth, Math.max(minWidth, startWidth.current+delta));
        setWidth(next);
    };
    const onPointerUp=() => {
        window.removeEventListener('pointermove', onPointerMove);
        window.removeEventListener('pointerup', onPointerUp);
    };
    const onPointerDown=(e: React.PointerEvent<HTMLDivElement>) => {
        e.preventDefault();
        startX.current=e.clientX;
        startWidth.current=width;
        window.addEventListener('pointermove', onPointerMove);
        window.addEventListener('pointerup', onPointerUp);
    };
    return (
        <div className={`relative hidden md:block ${className}`} style={{width: `${width}px`}}>
            {children}
            <div
                role="separator"
                aria-orientation="vertical"
                aria-label={t('common.resize')}
                onPointerDown={onPointerDown}
                className="absolute right-0 top-0 h-full w-1 cursor-col-resize bg-[var(--color-text-muted)] hover:bg-primary"
            />
        </div>
    );
}
