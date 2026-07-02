import {useQuery} from '@tanstack/react-query';
import {getTtsHealth, listTtsVoices, synthesizeSpeech} from '../api/endpoints/tts';
import type {SynthesisResultDto, TtsHealth, VoiceInfoDto} from '../api/types';
export function useTts(){
    const {data: voices, isLoading}=useQuery({
        queryKey: ['tts-voices'],
        queryFn: () => listTtsVoices(),
    });
    const {data: ttsHealth}=useQuery({
        queryKey: ['tts-health'],
        queryFn: () => getTtsHealth(),
    });
    const synthesize=(text: string, voiceId: string): Promise<SynthesisResultDto> => synthesizeSpeech(text, voiceId);
    return{
        voices: (voices ?? []) as VoiceInfoDto[],
        synthesize,
        ttsHealth: ttsHealth as TtsHealth|undefined,
        isLoading,
    };
}
