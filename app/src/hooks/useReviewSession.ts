import {useCallback, useState} from 'react';
import {advanceSession, getDueCards, getSessionProgress, startStudySession, submitAnswer} from '../api/endpoints/review';
import type {Answer, CardWithMeta, Feedback, Question, SessionProgress} from '../api/types';
export interface ReviewSessionApi{
    sessionId: string|null;
    question: Question|null;
    feedback: Feedback|null;
    progress: SessionProgress|null;
    isLoading: boolean;
    error: string|null;
    loadDueCards: (profileId: number, limit: number) => Promise<CardWithMeta[]>;
    start: (cardIds: number[], modeId: string, settings?: unknown) => Promise<void>;
    submit: (answer: Answer) => Promise<void>;
    reset: () => void;
}
export function useReviewSession(): ReviewSessionApi{
    const [sessionId, setSessionId]=useState<string|null>(null);
    const [question, setQuestion]=useState<Question|null>(null);
    const [feedback, setFeedback]=useState<Feedback|null>(null);
    const [progress, setProgress]=useState<SessionProgress|null>(null);
    const [isLoading, setIsLoading]=useState(false);
    const [error, setError]=useState<string|null>(null);
    const loadDueCards=useCallback((profileId: number, limit: number) => getDueCards(profileId, limit), []);
    const start=useCallback(async (cardIds: number[], modeId: string, settings?: unknown) => {
        setIsLoading(true);
        setError(null);
        try{
            const handle=await startStudySession(cardIds, modeId, settings ?? {});
            setSessionId(handle.session_id);
            setQuestion(handle.first_question);
            setFeedback(null);
            const prog=await getSessionProgress(handle.session_id);
            setProgress(prog);
        }
        catch(e){
            setError(e instanceof Error ? e.message : String(e));
        }
        finally{
            setIsLoading(false);
        }
    }, []);
    const submit=useCallback(async (answer: Answer) => {
        if(!sessionId){
            return;
        }
        setIsLoading(true);
        setError(null);
        try{
            const fb=await submitAnswer(sessionId, answer);
            setFeedback(fb);
            const next=await advanceSession(sessionId);
            setQuestion(next);
            const prog=await getSessionProgress(sessionId);
            setProgress(prog);
        }
        catch(e){
            setError(e instanceof Error ? e.message : String(e));
        }
        finally{
            setIsLoading(false);
        }
    }, [sessionId]);
    const reset=useCallback(() => {
        setSessionId(null);
        setQuestion(null);
        setFeedback(null);
        setProgress(null);
        setError(null);
        setIsLoading(false);
    }, []);
    return{sessionId, question, feedback, progress, isLoading, error, loadDueCards, start, submit, reset};
}
