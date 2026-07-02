import {api} from '../client';
import type {SynthesisResultDto, TtsHealth, VoiceInfoDto} from '../types';
export function listTtsVoices(): Promise<VoiceInfoDto[]>{
    return api.invoke<VoiceInfoDto[]>('list_tts_voices');
}
export function synthesizeSpeech(text: string, voiceId: string): Promise<SynthesisResultDto>{
    return api.invoke<SynthesisResultDto>('synthesize_speech', {text, voiceId});
}
export function getTtsHealth(): Promise<TtsHealth>{
    return api.invoke<TtsHealth>('get_tts_health');
}
