import type {gsap} from 'gsap';
export type Easing='power1'|'power2'|'power3'|'power4'|'back'|'elastic'|'bounce'|'none';
export interface MotionOptions{
    duration?: number;
    delay?: number;
    ease?: Easing;
    repeat?: number;
    yoyo?: boolean;
}
export interface FadeOptions extends MotionOptions{
    from?: number;
    to?: number;
}
export const REDUCED_MOTION_MEDIA='(prefers-reduced-motion: reduce)';
export function prefersReducedMotion(window: Window): boolean{
    return window.matchMedia(REDUCED_MOTION_MEDIA).matches;
}
export async function fadeIn(target: Element, options: FadeOptions={}, timeline?: typeof gsap): Promise<void>{
    if(!timeline){
        return;
    }
    const {duration=0.3, delay=0, ease='power2.out', from=0, to=1, repeat=0, yoyo=false}=options;
    await timeline.fromTo(target, {opacity: from}, {opacity: to, duration, delay, ease, repeat, yoyo});
}
export async function fadeOut(target: Element, options: FadeOptions={}, timeline?: typeof gsap): Promise<void>{
    if(!timeline){
        return;
    }
    const {duration=0.3, delay=0, ease='power2.in', from=1, to=0, repeat=0, yoyo=false}=options;
    await timeline.fromTo(target, {opacity: from}, {opacity: to, duration, delay, ease, repeat, yoyo});
}
export interface SlideOptions extends MotionOptions{
    distance?: number;
    direction?: 'up'|'down'|'left'|'right';
}
const DIRECTION_OFFSET: Record<NonNullable<SlideOptions['direction']>, {x: number; y: number}>={
    up: {x: 0, y: 20},
    down: {x: 0, y: -20},
    left: {x: 20, y: 0},
    right: {x: -20, y: 0},
};
export async function slideIn(target: Element, options: SlideOptions={}, timeline?: typeof gsap): Promise<void>{
    if(!timeline){
        return;
    }
    const {duration=0.4, delay=0, ease='power3.out', distance=20, direction='up', repeat=0, yoyo=false}=options;
    const offset=DIRECTION_OFFSET[direction];
    const x=offset.x*(distance/20);
    const y=offset.y*(distance/20);
    await timeline.fromTo(target, {opacity: 0, x, y}, {opacity: 1, x: 0, y: 0, duration, delay, ease, repeat, yoyo});
}
export async function pulse(target: Element, timeline?: typeof gsap): Promise<void>{
    if(!timeline){
        return;
    }
    await timeline.fromTo(target, {scale: 1}, {scale: 1.05, duration: 0.15, ease: 'power2.out', yoyo: true, repeat: 1});
}
