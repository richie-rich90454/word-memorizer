-- 001_initial.sql: Initial schema for word-memorizer.
-- Creates: profile, deck, card, skill_progress, achievement, gamification_stats.
-- Per AGENTS.md §12: every table has uuid (SaaS reservation) + updated_at.

CREATE TABLE profile(
    id TEXT PRIMARY KEY NOT NULL,
    uuid TEXT NOT NULL UNIQUE DEFAULT (lower(hex(randomblob(16)))),
    display_name TEXT NOT NULL,
    native_language TEXT NOT NULL DEFAULT 'zh',
    target_language TEXT NOT NULL DEFAULT 'en',
    daily_goal INTEGER NOT NULL DEFAULT 20,
    timezone TEXT NOT NULL DEFAULT 'UTC',
    settings TEXT NOT NULL DEFAULT '{}',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE deck(
    id TEXT PRIMARY KEY NOT NULL,
    uuid TEXT NOT NULL UNIQUE DEFAULT (lower(hex(randomblob(16)))),
    profile_id TEXT NOT NULL,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    source_language TEXT NOT NULL,
    target_language TEXT NOT NULL,
    is_public INTEGER NOT NULL DEFAULT 0,
    tags TEXT NOT NULL DEFAULT '[]',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (profile_id) REFERENCES profile(id) ON DELETE CASCADE
);
CREATE INDEX idx_deck_profile_id ON deck(profile_id);
CREATE INDEX idx_deck_is_public ON deck(is_public);

CREATE TABLE card(
    id TEXT PRIMARY KEY NOT NULL,
    uuid TEXT NOT NULL UNIQUE DEFAULT (lower(hex(randomblob(16)))),
    deck_id TEXT NOT NULL,
    term TEXT NOT NULL,
    phonetic TEXT,
    part_of_speech TEXT,
    definitions TEXT NOT NULL DEFAULT '[]',
    examples TEXT NOT NULL DEFAULT '[]',
    pronunciations TEXT NOT NULL DEFAULT '[]',
    morphology TEXT,
    data TEXT NOT NULL DEFAULT '{}',
    audio_urls TEXT NOT NULL DEFAULT '[]',
    image_urls TEXT NOT NULL DEFAULT '[]',
    tags TEXT NOT NULL DEFAULT '[]',
    difficulty REAL NOT NULL DEFAULT 0.0,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (deck_id) REFERENCES deck(id) ON DELETE CASCADE
);
CREATE INDEX idx_card_deck_id ON card(deck_id);
CREATE INDEX idx_card_term ON card(term);

CREATE TABLE skill_progress(
    id TEXT PRIMARY KEY NOT NULL,
    uuid TEXT NOT NULL UNIQUE DEFAULT (lower(hex(randomblob(16)))),
    card_id TEXT NOT NULL,
    profile_id TEXT NOT NULL,
    skill TEXT NOT NULL,
    ease_factor REAL NOT NULL DEFAULT 2.5,
    interval_days INTEGER NOT NULL DEFAULT 0,
    repetitions INTEGER NOT NULL DEFAULT 0,
    next_review TEXT NOT NULL,
    last_review TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (card_id) REFERENCES card(id) ON DELETE CASCADE,
    FOREIGN KEY (profile_id) REFERENCES profile(id) ON DELETE CASCADE
);
CREATE INDEX idx_skill_progress_card_id ON skill_progress(card_id);
CREATE INDEX idx_skill_progress_profile_id ON skill_progress(profile_id);
CREATE INDEX idx_skill_progress_next_review ON skill_progress(next_review);
CREATE INDEX idx_skill_progress_skill ON skill_progress(skill);
CREATE UNIQUE INDEX idx_skill_progress_card_profile_skill ON skill_progress(card_id, profile_id, skill);

CREATE TABLE achievement(
    id TEXT PRIMARY KEY NOT NULL,
    uuid TEXT NOT NULL UNIQUE DEFAULT (lower(hex(randomblob(16)))),
    profile_id TEXT NOT NULL,
    achievement_key TEXT NOT NULL,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    unlocked_at TEXT NOT NULL DEFAULT (datetime('now')),
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (profile_id) REFERENCES profile(id) ON DELETE CASCADE
);
CREATE INDEX idx_achievement_profile_id ON achievement(profile_id);
CREATE UNIQUE INDEX idx_achievement_profile_key ON achievement(profile_id, achievement_key);

CREATE TABLE gamification_stats(
    id TEXT PRIMARY KEY NOT NULL,
    uuid TEXT NOT NULL UNIQUE DEFAULT (lower(hex(randomblob(16)))),
    profile_id TEXT NOT NULL,
    total_xp INTEGER NOT NULL DEFAULT 0,
    current_streak INTEGER NOT NULL DEFAULT 0,
    longest_streak INTEGER NOT NULL DEFAULT 0,
    last_review_date TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (profile_id) REFERENCES profile(id) ON DELETE CASCADE
);
CREATE UNIQUE INDEX idx_gamification_stats_profile_id ON gamification_stats(profile_id);
