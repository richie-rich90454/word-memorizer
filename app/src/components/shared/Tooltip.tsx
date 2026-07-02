import type {ReactNode} from 'react';
import * as TooltipPrimitive from '@radix-ui/react-tooltip';
interface TooltipProps{
    children: ReactNode;
    label: string;
    side?: 'top'|'right'|'bottom'|'left';
}
export function Tooltip({children, label, side='top'}: TooltipProps){
    return (
        <TooltipPrimitive.Provider delayDuration={300}>
            <TooltipPrimitive.Root>
                <TooltipPrimitive.Trigger asChild>
                    <span className="inline-flex">{children}</span>
                </TooltipPrimitive.Trigger>
                <TooltipPrimitive.Portal>
                    <TooltipPrimitive.Content
                        side={side}
                        className="z-50 rounded bg-[var(--color-text)] px-2 py-1 text-xs text-[var(--color-bg)] shadow-lg"
                    >
                        {label}
                        <TooltipPrimitive.Arrow className="fill-[var(--color-text)]"/>
                    </TooltipPrimitive.Content>
                </TooltipPrimitive.Portal>
            </TooltipPrimitive.Root>
        </TooltipPrimitive.Provider>
    );
}
