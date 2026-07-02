//! Internationalisation Tauri commands (PLAN.md §5.2, §15).
//!
//! Returns localised strings as a JSON object keyed by string ID. Phase 2
//! ships a hardcoded string set for `en` and `zh`; a later phase will load
//! Fluent `.ftl` files from the resource directory via the `fluent` crate
//! (PLAN.md §15.1).
/// Metadata for one supported locale.
#[derive(serde::Serialize)]
pub struct LocaleInfo{
    /// BCP-47 language code (e.g. `"en"`, `"zh"`).
    pub code: String,
    /// Human-readable name in the locale's own language.
    pub name: String,
}
/// Return all localised strings for `locale` as a JSON object keyed by
/// string ID. Falls back to English for unknown locales.
#[tauri::command]
pub async fn get_all_strings(locale: String) -> Result<serde_json::Value, String>{
    match locale.as_str(){
        "en" => Ok(english_strings()),
        "zh" => Ok(chinese_strings()),
        _ => Ok(english_strings()),
    }
}
/// List all supported locales.
#[tauri::command]
pub async fn list_locales() -> Result<Vec<LocaleInfo>, String>{
    Ok(supported_locales())
}
/// Static list of locales supported by the app (PLAN.md §15).
///
/// Exposed as a private helper so tests can assert on the exact contents
/// without driving the async command.
fn supported_locales() -> Vec<LocaleInfo>{
    vec![
        LocaleInfo{ code: "en".to_string(), name: "English".to_string() },
        LocaleInfo{ code: "zh".to_string(), name: "中文".to_string() },
        LocaleInfo{ code: "de".to_string(), name: "Deutsch".to_string() },
        LocaleInfo{ code: "fr".to_string(), name: "Français".to_string() },
        LocaleInfo{ code: "ja".to_string(), name: "日本語".to_string() },
        LocaleInfo{ code: "ko".to_string(), name: "한국어".to_string() },
        LocaleInfo{ code: "es".to_string(), name: "Español".to_string() },
        LocaleInfo{ code: "vi".to_string(), name: "Tiếng Việt".to_string() },
    ]
}
fn english_strings() -> serde_json::Value{
    serde_json::json!({
        "app.title": "Word Memorizer",
        "deck.empty.title": "No decks yet",
        "deck.empty.action": "Create your first deck",
        "deck.create": "Create Deck",
        "deck.delete": "Delete Deck",
        "card.create": "Add Card",
        "card.edit": "Edit Card",
        "review.grade.forgot": "Forgot",
        "review.grade.hard": "Hard",
        "review.grade.good": "Good",
        "review.grade.easy": "Easy",
        "review.grade.perfect": "Perfect",
        "review.session.complete": "Session Complete",
        "stats.level": "Level",
        "stats.streak": "Streak",
        "stats.xp": "XP",
        "stats.achievements": "Achievements",
        "settings.appearance": "Appearance",
        "settings.audio": "Audio",
        "settings.language": "Language",
        "settings.backup": "Backup",
        "settings.plugins": "Plugins",
        "common.cancel": "Cancel",
        "common.save": "Save",
        "common.delete": "Delete",
        "common.confirm": "Confirm"
    })
}
fn chinese_strings() -> serde_json::Value{
    serde_json::json!({
        "app.title": "背单词",
        "deck.empty.title": "还没有词牌组",
        "deck.empty.action": "创建你的第一个词牌组",
        "deck.create": "创建词牌组",
        "deck.delete": "删除词牌组",
        "card.create": "添加卡片",
        "card.edit": "编辑卡片",
        "review.grade.forgot": "忘了",
        "review.grade.hard": "困难",
        "review.grade.good": "良好",
        "review.grade.easy": "简单",
        "review.grade.perfect": "完美",
        "review.session.complete": "学习完成",
        "stats.level": "等级",
        "stats.streak": "连续天数",
        "stats.xp": "经验值",
        "stats.achievements": "成就",
        "settings.appearance": "外观",
        "settings.audio": "音频",
        "settings.language": "语言",
        "settings.backup": "备份",
        "settings.plugins": "插件",
        "common.cancel": "取消",
        "common.save": "保存",
        "common.delete": "删除",
        "common.confirm": "确认"
    })
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn english_strings_have_expected_keys(){
        let strings=english_strings();
        assert!(strings.get("app.title").is_some());
        assert!(strings.get("deck.empty.title").is_some());
        assert!(strings.get("review.grade.good").is_some());
    }
    #[test]
    fn chinese_strings_have_expected_keys(){
        let strings=chinese_strings();
        assert!(strings.get("app.title").is_some());
        assert_eq!(strings.get("app.title").unwrap(), "背单词");
    }
    #[test]
    fn list_locales_has_eight_entries(){
        let locales=supported_locales();
        assert_eq!(locales.len(), 8);
    }
    #[test]
    fn list_locales_includes_english_and_chinese(){
        let locales=supported_locales();
        let codes: Vec<&str>=locales.iter().map(|l| l.code.as_str()).collect();
        assert!(codes.contains(&"en"));
        assert!(codes.contains(&"zh"));
    }
    #[test]
    fn supported_locales_returns_unique_codes(){
        let locales=supported_locales();
        let mut codes: Vec<String>=locales.iter().map(|l| l.code.clone()).collect();
        codes.sort();
        codes.dedup();
        assert_eq!(codes.len(), locales.len());
    }
}
