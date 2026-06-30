//! Integration tests for the SM‑2 engine and DI wiring (Group F, Task 37).
//!
//! These tests exercise the real [`Sm2Engine`] and [`MockTtsEngine`] from the
//! `engine` crate, both directly and through the `ServiceContainer` built via
//! `ContainerBuilder`. They are the end-to-end wiring tests referenced by the
//! `#[cfg(test)]` module in `core/src/di/container.rs`.
use std::path::PathBuf;
use std::sync::Arc;
use word_memorizer_core::di::container::{ContainerBuilder, ServiceContainer};
use word_memorizer_core::error::CoreError;
use word_memorizer_core::events::EventBus;
use word_memorizer_core::models::progress::{Skill, SkillProgress};
use word_memorizer_core::models::word::WordEntry;
use word_memorizer_core::plugin::PluginManager;
use word_memorizer_core::traits::dictionary::{DictionaryService, LookupOptions};
use word_memorizer_core::traits::srs_engine::{Grade, ReviewContext, SrsEngine};
use word_memorizer_engine::srs::Sm2Engine;
use word_memorizer_engine::tts::MockTtsEngine;
/// Minimal `DictionaryService` stub returning empty results.
struct StubDictionaryService;
impl DictionaryService for StubDictionaryService{
    fn lookup_all(&self, _term: &str, _options: &LookupOptions) -> Result<Vec<WordEntry>, CoreError>{
        Ok(Vec::new())
    }
    fn list_engines(&self) -> Vec<String>{
        vec!["stub_dict".to_string()]
    }
}
/// Build a `ServiceContainer` wired with the real `Sm2Engine` and `MockTtsEngine`.
fn build_container() -> ServiceContainer{
    let bus=Arc::new(EventBus::new());
    let manager=Arc::new(PluginManager::new(PathBuf::from("mods"), bus.clone()));
    ContainerBuilder::new()
        .srs_engine(Box::new(Sm2Engine::new()))
        .tts_engine(Box::new(MockTtsEngine::new()))
        .dictionary_service(Box::new(StubDictionaryService))
        .event_bus(bus)
        .plugin_manager(manager)
        .build()
        .expect("container should build with Sm2Engine and MockTtsEngine")
}
/// Create a `SkillProgress` for testing with the given ease, interval, and reps.
fn make_progress(card_id: i64, ease: f64, interval: i32, reps: i32) -> SkillProgress{
    SkillProgress{
        id: card_id,
        card_id,
        profile_id: 1,
        skill: Skill::Reading,
        ease_factor: ease,
        interval_days: interval,
        repetitions: reps,
        next_review: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
        last_review: Some(chrono::DateTime::from_timestamp(1699900000, 0).unwrap().naive_utc()),
    }
}
/// Review context used by all tests (no frequency, mid proficiency).
fn review_context() -> ReviewContext{
    ReviewContext{ card_frequency: None, user_proficiency_level: 0.5 }
}
#[test]
fn container_wires_sm2_and_mock_tts(){
    let container=build_container();
    assert_eq!(container.srs_engine().initial_interval(), chrono::Duration::days(1));
    assert_eq!(container.tts_engine().id(), "mock-tts");
    assert_eq!(container.dictionary_service().list_engines(), vec!["stub_dict".to_string()]);
    // Exercise a real review through the container's SRS engine.
    let progress=make_progress(1, 2.5, 0, 0);
    let result=container.srs_engine().review(&progress, Grade::Good, &review_context()).expect("review ok");
    assert_eq!(result.interval_days, 1);
    assert_eq!(result.repetitions, 1);
}
#[test]
fn multi_card_review_progression(){
    let engine=Sm2Engine::new();
    let ctx=review_context();
    let mut cards=[
        make_progress(1, 2.5, 0, 0),
        make_progress(2, 2.5, 0, 0),
        make_progress(3, 2.5, 0, 0),
    ];
    for card in cards.iter_mut(){
        // First Good: reps 0→1, interval=1
        let r1=engine.review(card, Grade::Good, &ctx).expect("review 1 ok");
        assert_eq!(r1.repetitions, 1);
        assert_eq!(r1.interval_days, 1);
        *card=r1;
        // Second Good: reps 1→2, interval=6
        let r2=engine.review(card, Grade::Good, &ctx).expect("review 2 ok");
        assert_eq!(r2.repetitions, 2);
        assert_eq!(r2.interval_days, 6);
        *card=r2;
        // Third Good: reps 2→3, interval=round(6*2.5*jitter) in [14, 16]
        let r3=engine.review(card, Grade::Good, &ctx).expect("review 3 ok");
        assert_eq!(r3.repetitions, 3);
        assert!(r3.interval_days >= 14 && r3.interval_days <= 16, "card {} interval {} not in [14, 16]", card.card_id, r3.interval_days);
    }
}
#[test]
fn lapse_then_recovery(){
    let engine=Sm2Engine::new();
    let ctx=review_context();
    let mut progress=make_progress(1, 2.5, 30, 3);
    // Lapse: Forgot grade resets reps and interval; ease=(2.5-0.8)*1.3=2.21
    let lapsed=engine.review(&progress, Grade::Forgot, &ctx).expect("lapse ok");
    assert_eq!(lapsed.repetitions, 0);
    assert_eq!(lapsed.interval_days, 1);
    assert!((lapsed.ease_factor - 2.21).abs() < 0.01, "lapse ease {} should be ~2.21 = (2.5-0.8)*1.3", lapsed.ease_factor);
    progress=lapsed;
    // Recovery: first Good after lapse → reps 0→1, interval=1
    let r1=engine.review(&progress, Grade::Good, &ctx).expect("recovery 1 ok");
    assert_eq!(r1.repetitions, 1);
    assert_eq!(r1.interval_days, 1);
    progress=r1;
    // Second Good: reps 1→2, interval=6
    let r2=engine.review(&progress, Grade::Good, &ctx).expect("recovery 2 ok");
    assert_eq!(r2.repetitions, 2);
    assert_eq!(r2.interval_days, 6);
    progress=r2;
    // Third Good: reps 2→3, interval=round(6*2.21*jitter) in [12, 15]
    let r3=engine.review(&progress, Grade::Good, &ctx).expect("recovery 3 ok");
    assert_eq!(r3.repetitions, 3);
    assert!(r3.interval_days >= 12 && r3.interval_days <= 15, "recovery interval {} not in [12, 15]", r3.interval_days);
}
