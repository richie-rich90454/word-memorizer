import {api} from '../client';
import type {Answer, CardWithMeta, Feedback, Grade, Question, SessionProgress, Skill, SkillProgress, StudySessionHandle} from '../types';
export function getDueCards(profileId: number, limit: number): Promise<CardWithMeta[]>{
    return api.invoke<CardWithMeta[]>('get_due_cards', {profileId: String(profileId), limit});
}
export function submitReview(cardId: number, profileId: number, grade: Grade, skill: Skill): Promise<SkillProgress>{
    return api.invoke<SkillProgress>('submit_review', {cardId: String(cardId), profileId: String(profileId), grade, skill});
}
export function startStudySession(cardIds: number[], modeId: string, settings: unknown): Promise<StudySessionHandle>{
    return api.invoke<StudySessionHandle>('start_study_session', {cardIds: cardIds.map(String), modeId, settings});
}
export function submitAnswer(sessionId: string, answer: Answer): Promise<Feedback>{
    return api.invoke<Feedback>('submit_answer', {sessionId, answer});
}
export function advanceSession(sessionId: string): Promise<Question|null>{
    return api.invoke<Question|null>('advance_session', {sessionId});
}
export function getSessionProgress(sessionId: string): Promise<SessionProgress>{
    return api.invoke<SessionProgress>('get_session_progress', {sessionId});
}
