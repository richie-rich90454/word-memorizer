export type Skill='Reading'|'Listening'|'Writing'|'Recognition';
export type Grade='forgot'|'hard'|'good'|'easy'|'perfect';
export type QuestionType='FrontText'|'Audio'|'Cloze'|'MultipleChoice'|'TypedProduction';
export type PartOfSpeech='Noun'|'Pronoun'|'Verb'|'Adjective'|'Adverb'|'Preposition'|'Conjunction'|'Interjection'|{Other: string};
export interface Pronunciation{
    ipa: string|null;
    audio: Record<string, string>;
}
export interface Definition{
    text: string;
    example: string|null;
    synonyms: string[];
    source: string|null;
}
export interface ExampleSentence{
    sentence: string;
    translation: string|null;
}
export interface WordMorphology{
    prefix: string|null;
    root: string|null;
    suffix: string|null;
    components: string[];
}
export interface PosEntry{
    pos: PartOfSpeech;
    definitions: Definition[];
}
export interface WordEntry{
    spelling: string;
    pronunciation: Pronunciation|null;
    pos_entries: PosEntry[];
    examples: ExampleSentence[];
    synonyms: string[];
    antonyms: string[];
    frequency: number|null;
    etymology: string|null;
    morphology: WordMorphology|null;
    tags: string[];
    extensions: Record<string, unknown>;
}
export interface Profile{
    id: number;
    name: string;
    uuid: string;
    locale: string;
    daily_goal_xp: number;
    created_at: string;
    updated_at: string;
}
export interface Deck{
    id: number;
    profile_id: number;
    name: string;
    description: string|null;
    uuid: string;
    is_public: boolean;
    created_at: string;
    updated_at: string;
}
export interface SkillProgress{
    id: number;
    card_id: number;
    profile_id: number;
    skill: Skill;
    ease_factor: number;
    interval_days: number;
    repetitions: number;
    next_review: string;
    last_review: string|null;
}
export interface Card{
    id: number;
    deck_id: number;
    spelling: string;
    data: WordEntry;
    audio_urls: string[];
    image_urls: string[];
    uuid: string;
    created_at: string;
    updated_at: string;
}
export interface CardWithMeta{
    card: Card;
    progress: SkillProgress[];
}
export interface ReviewContext{
    card_frequency: number|null;
    user_proficiency_level: number;
}
export interface Question{
    card_id: number;
    skill: Skill;
    question_type: QuestionType;
    prompt: string;
    render_schema: unknown;
    expected_answer: string|null;
}
export interface Answer{
    text: string;
    chosen_option: number|null;
}
export interface Feedback{
    correct: boolean;
    grade: number;
    explanation: string|null;
    xp_earned: number;
}
export interface ModeConfig{
    mode_id: string;
    settings: unknown;
}
export interface SessionProgress{
    total: number;
    answered: number;
    correct: number;
}
export interface StudySessionHandle{
    session_id: string;
    first_question: Question|null;
    total: number;
}
export interface XpRecord{
    id: number;
    profile_id: number;
    amount: number;
    reason: string;
    created_at: string;
}
export interface Achievement{
    id: string;
    name: string;
    description: string;
    unlocked_at: string|null;
}
export interface StreakData{
    profile_id: number;
    current_streak: number;
    longest_streak: number;
    last_review_date: string|null;
    freezes_available: number;
}
export interface GamificationStats{
    total_xp: number;
    current_streak: number;
    longest_streak: number;
}
export interface GamificationResult{
    xp_earned: number;
    leveled_up: boolean;
    new_level: number|null;
}
export interface VoiceInfo{
    id: string;
    display_name: string;
    language: string;
    sample_rate: number;
}
export interface SynthesisRequest{
    text: string;
    voice_id: string;
    speed: number;
    pitch: number;
}
export interface SynthesisResult{
    audio_bytes: number[];
    mime_type: string;
    duration_ms: number;
}
export interface VoiceInfoDto{
    id: string;
    display_name: string;
    language: string;
    sample_rate: number;
}
export interface SynthesisResultDto{
    mime_type: string;
    duration_ms: number;
    audio_bytes: number[];
}
export interface TtsHealth{
    status: string;
    engine_id: string;
    daemon_running: boolean;
}
export interface ImportedCard{
    card: Card;
    source_line: number|null;
    warnings: string[];
}
export interface ImportedCardDto{
    card: Card;
    source_line: number|null;
    warnings: string[];
}
export interface ImportOptions{
    source_path: string;
    target_deck_id: string;
    allow_duplicates: boolean;
    tag_prefix: string|null;
}
export interface ExportOptions{
    destination_path: string;
    include_audio: boolean;
    include_images: boolean;
    deck_ids: string[];
}
export interface PluginInfo{
    id: string;
    name: string;
    version: string;
    author: string;
    description: string;
    is_loaded: boolean;
}
export interface BackupInfo{
    file_name: string;
    file_path: string;
    size_bytes: number;
}
export interface LocaleInfo{
    code: string;
    name: string;
}
export interface DiHealth{
    status: string;
    srs_engine: string;
    tts_engine: string;
}
export interface ReviewRecord{
    card_id: string;
    reviewed_at: string;
    grade: number;
}
export interface StatsResponse{
    total_xp: number;
    current_streak: number;
    longest_streak: number;
    level: number;
    achievements: Achievement[];
}
export type LocalizedStrings=Record<string, string>;
