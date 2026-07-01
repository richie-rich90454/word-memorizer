//! Card rendering interface (PLAN.md §4.2, AGENTS.md §5.2).
//!
//! [`CardRenderer`] is the strategy interface that turns a [`Card`] into the
//! declarative HTML/CSS schema the thin React UI renders. The default
//! renderer produces the standard front/back layout; plugins can supply
//! custom renderers (e.g. a hanzi-radical layout) via `Box<dyn CardRenderer>`.
use crate::error::CoreError;
use crate::models::card::Card;
/// Rendered card payload consumed by the frontend.
#[derive(Debug, Clone)]
pub struct RenderedCard{
    /// HTML for the card front.
    pub front_html: String,
    /// HTML for the card back.
    pub back_html: String,
    /// CSS scoped to this card's HTML.
    pub css: String,
    /// Asset URLs (images, audio) the HTML references.
    pub assets: Vec<String>,
}
/// Caller-supplied options steering the render.
#[derive(Debug, Clone)]
pub struct RenderOptions{
    /// Theme identifier (e.g. `"default"`, `"high_contrast"`).
    pub theme: String,
    /// Whether to include pronunciation in the output.
    pub show_pronunciation: bool,
    /// Whether to include example sentences in the output.
    pub show_examples: bool,
    /// Whether to include morphology breakdown in the output.
    pub show_morphology: bool,
}
impl Default for RenderOptions{
    fn default() -> Self{
        RenderOptions{ theme: "default".to_string(), show_pronunciation: true, show_examples: true, show_morphology: false }
    }
}
/// Strategy interface for rendering a card to a UI schema.
pub trait CardRenderer: Send+Sync{
    /// Stable renderer identifier (e.g. `"default"`, `"hanzi"`).
    fn id(&self) -> &str;
    /// Render `card` according to `options`.
    fn render(&self, card: &Card, options: &RenderOptions) -> Result<RenderedCard, CoreError>;
}
#[cfg(test)]
mod tests{
    use super::*;
    use std::collections::BTreeMap;
    use crate::models::word::WordEntry;
    fn sample_card(spelling: &str) -> Card{
        Card{
            id: 1,
            deck_id: 1,
            spelling: spelling.to_string(),
            data: WordEntry{
                spelling: spelling.to_string(),
                pronunciation: None,
                pos_entries: vec![],
                examples: vec![],
                synonyms: vec![],
                antonyms: vec![],
                frequency: None,
                etymology: None,
                morphology: None,
                tags: vec![],
                extensions: BTreeMap::new(),
            },
            audio_urls: vec![],
            image_urls: vec![],
            uuid: "550e8400-e29b-41d4-a716-446655440000".to_string(),
            created_at: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
            updated_at: chrono::DateTime::from_timestamp(1700000000, 0).unwrap().naive_utc(),
        }
    }
    struct PlainTextRenderer;
    impl CardRenderer for PlainTextRenderer{
        fn id(&self) -> &str{
            "plain_text"
        }
        fn render(&self, card: &Card, _options: &RenderOptions) -> Result<RenderedCard, CoreError>{
            Ok(RenderedCard{
                front_html: card.spelling.clone(),
                back_html: card.data.spelling.clone(),
                css: String::new(),
                assets: vec![],
            })
        }
    }
    fn _assert_object_safe(_: Box<dyn CardRenderer>){}
    #[test]
    fn plain_text_renderer_emits_spelling(){
        let renderer=PlainTextRenderer;
        let card=sample_card("apple");
        let opts=RenderOptions::default();
        let rendered=renderer.render(&card, &opts).expect("render ok");
        assert_eq!(rendered.front_html, "apple");
        assert_eq!(rendered.back_html, "apple");
        assert!(rendered.css.is_empty());
        assert!(rendered.assets.is_empty());
        assert_eq!(renderer.id(), "plain_text");
    }
    #[test]
    fn render_options_default_is_sensible(){
        let opts=RenderOptions::default();
        assert_eq!(opts.theme, "default");
        assert!(opts.show_pronunciation);
        assert!(opts.show_examples);
        assert!(!opts.show_morphology);
    }
}
