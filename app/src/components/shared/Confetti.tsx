import {useEffect, useRef} from 'react';
import type {ReactNode} from 'react';
import {useUiStore} from '../../stores/uiStore';
interface ConfettiProps{
    trigger: unknown;
    children?: ReactNode;
}
interface Particle{
    x: number;
    y: number;
    vx: number;
    vy: number;
    color: string;
    rotation: number;
    rotationSpeed: number;
    size: number;
}
const COLORS=['#0C4A33', '#F0FDF7', '#10B981', '#FBBF24', '#F87171', '#60A5FA'];
export function Confetti({trigger, children}: ConfettiProps){
    const {highContrast}=useUiStore();
    const canvasRef=useRef<HTMLCanvasElement|null>(null);
    const animationRef=useRef<number|null>(null);
    const particlesRef=useRef<Particle[]>([]);
    const fire=() => {
        const canvas=canvasRef.current;
        if(!canvas){
            return;
        }
        const ctx=canvas.getContext('2d');
        if(!ctx){
            return;
        }
        const width=canvas.width=canvas.clientWidth;
        const height=canvas.height=canvas.clientHeight;
        const particles: Particle[]=[];
        for(let i=0; i<80; i++){
            const angle=Math.random()*Math.PI*2;
            const speed=2+Math.random()*4;
            particles.push({
                x: width/2,
                y: height/2,
                vx: Math.cos(angle)*speed,
                vy: Math.sin(angle)*speed-2,
                color: COLORS[Math.floor(Math.random()*COLORS.length)] ?? '#0C4A33',
                rotation: Math.random()*Math.PI*2,
                rotationSpeed: (Math.random()-0.5)*0.2,
                size: 4+Math.random()*4,
            });
        }
        particlesRef.current=particles;
        const animate=() => {
            ctx.clearRect(0, 0, width, height);
            const remaining: Particle[]=[];
            for(const p of particles){
                p.vy+=0.15;
                p.x+=p.vx;
                p.y+=p.vy;
                p.rotation+=p.rotationSpeed;
                if(p.y<height+10){
                    remaining.push(p);
                    ctx.save();
                    ctx.translate(p.x, p.y);
                    ctx.rotate(p.rotation);
                    ctx.fillStyle=p.color;
                    ctx.fillRect(-p.size/2, -p.size/2, p.size, p.size*0.6);
                    ctx.restore();
                }
            }
            if(remaining.length>0){
                animationRef.current=requestAnimationFrame(animate);
            }
            else{
                ctx.clearRect(0, 0, width, height);
            }
        };
        animate();
    };
    useEffect(() => {
        if(trigger){
            fire();
        }
        return () => {
            if(animationRef.current!==null){
                cancelAnimationFrame(animationRef.current);
            }
        };
    }, [trigger]);
    if(highContrast){
        return <>{children}</>;
    }
    return (
        <div className="relative">
            {children}
            <canvas
                aria-hidden="true"
                ref={canvasRef}
                className="pointer-events-none absolute inset-0 h-full w-full"
            />
        </div>
    );
}
