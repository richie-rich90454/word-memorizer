//! English morphology analyzer (PLAN.md §4.5, AGENTS.md §5.2).
//!
//! [`EnglishMorphologyAnalyzer`] is a simple suffix-based implementation of
//! [`MorphologyAnalyzer`]. It decomposes a word into prefix/root/suffix
//! using a fixed list of common English affixes, and provides a
//! [`lemmatize`](EnglishMorphologyAnalyzer::lemmatize) helper that strips
//! inflectional suffixes to recover the dictionary form.
//!
//! The analysis is intentionally lightweight: it does not handle
//! consonant-vowel alternations (e.g. "happy" -> "happiness" drops the "y"),
//! irregular forms (e.g. "go" -> "went"), or Greek/Latinate roots. It is
//! good enough to power UI hints and root-grouping in the dictionary view.
use word_memorizer_core::error::CoreError;
use word_memorizer_core::models::word::WordMorphology;
use word_memorizer_core::traits::morphology::MorphologyAnalyzer;
/// Common English prefixes, checked in the order listed.
const PREFIXES: [&str; 10]=[
    "un", "re", "pre", "dis", "mis", "non", "anti", "de", "over", "under",
];
/// Common English suffixes, checked in the order listed.
const SUFFIXES: [&str; 22]=[
    "ing", "ed", "ly", "tion", "sion", "ment", "ness", "able", "ible", "ous",
    "ful", "less", "er", "or", "ist", "ism", "ize", "ise", "ate", "ity", "ant", "ent",
];
/// Vowels used by the doubled-consonant heuristic in [`EnglishMorphologyAnalyzer::lemmatize`].
const VOWELS: &str="aeiou";
/// Lightweight English [`MorphologyAnalyzer`] using suffix stripping.
///
/// Construct via [`EnglishMorphologyAnalyzer::new`] or [`Default`]. The
/// [`MorphologyAnalyzer::analyze`] method decomposes a word into
/// prefix/root/suffix; [`EnglishMorphologyAnalyzer::lemmatize`] strips
/// inflectional suffixes to recover the dictionary form.
pub struct EnglishMorphologyAnalyzer;
impl EnglishMorphologyAnalyzer{
    /// Create a new analyzer.
    pub fn new() -> Self{
        EnglishMorphologyAnalyzer
    }
    /// Strip common inflectional suffixes to recover the dictionary form.
    ///
    /// Examples: `running` -> `run`, `cats` -> `cat`, `happily` -> `happy`,
    /// `carried` -> `carry`, `faster` -> `fast`, `easier` -> `easy`.
    /// If no suffix matches, the lowercased input is returned unchanged.
    pub fn lemmatize(&self, word: &str) -> Result<String, CoreError>{
        let w=word.to_lowercase();
        if w.is_empty(){
            return Ok(w);
        }
        if let Some(stem)=Self::strip_suffix(&w, "ied"){
            return Ok(format!("{}y", stem));
        }
        if let Some(stem)=Self::strip_suffix(&w, "ily"){
            return Ok(format!("{}y", stem));
        }
        if let Some(stem)=Self::strip_suffix(&w, "ier"){
            return Ok(format!("{}y", stem));
        }
        if let Some(stem)=Self::strip_suffix(&w, "ing"){
            if Self::has_doubled_consonant(&stem){
                return Ok(stem[..stem.len()-1].to_string());
            }
            return Ok(stem);
        }
        if let Some(stem)=Self::strip_suffix(&w, "ed"){
            if Self::has_doubled_consonant(&stem){
                return Ok(stem[..stem.len()-1].to_string());
            }
            return Ok(stem);
        }
        if let Some(stem)=Self::strip_suffix(&w, "ly"){
            return Ok(stem);
        }
        if let Some(stem)=Self::strip_suffix(&w, "er"){
            return Ok(stem);
        }
        // Plural "s" — but not "ss" (e.g. "boss" stays "boss").
        if w.ends_with('s') && !w.ends_with("ss") && w.len()>1{
            return Ok(w[..w.len()-1].to_string());
        }
        Ok(w)
    }
    /// Strip `suffix` from `word` if `word` ends with it and is longer.
    /// Returns the stem (without the suffix) on success, or `None`.
    fn strip_suffix(word: &str, suffix: &str) -> Option<String>{
        if word.ends_with(suffix) && word.len()>suffix.len(){
            Some(word[..word.len()-suffix.len()].to_string())
        }
        else{
            None
        }
    }
    /// Return `true` if `stem` ends with a doubled consonant (e.g. "runn", "stopp").
    fn has_doubled_consonant(stem: &str) -> bool{
        let chars: Vec<char>=stem.chars().collect();
        if chars.len()<2{
            return false;
        }
        let last=chars[chars.len()-1];
        let prev=chars[chars.len()-2];
        last==prev && !VOWELS.contains(last)
    }
}
impl Default for EnglishMorphologyAnalyzer{
    fn default() -> Self{
        EnglishMorphologyAnalyzer
    }
}
impl MorphologyAnalyzer for EnglishMorphologyAnalyzer{
    fn id(&self) -> &str{
        "english"
    }
    fn analyze(&self, term: &str) -> Result<WordMorphology, CoreError>{
        let word=term.to_lowercase();
        let mut prefix: Option<String>=None;
        let mut remaining: &str=&word;
        for p in PREFIXES{
            if word.starts_with(p) && word.len()>p.len(){
                prefix=Some((*p).to_string());
                remaining=&word[p.len()..];
                break;
            }
        }
        let mut suffix: Option<String>=None;
        let mut root_str=remaining.to_string();
        for s in SUFFIXES{
            if remaining.ends_with(s) && remaining.len()>s.len(){
                suffix=Some((*s).to_string());
                root_str=remaining[..remaining.len()-s.len()].to_string();
                break;
            }
        }
        if root_str.is_empty(){
            root_str=word.clone();
        }
        let mut components: Vec<String>=Vec::new();
        if let Some(ref p)=prefix{
            components.push(p.clone());
        }
        components.push(root_str.clone());
        if let Some(ref s)=suffix{
            components.push(s.clone());
        }
        Ok(WordMorphology{
            prefix,
            root: Some(root_str),
            suffix,
            components,
        })
    }
    fn supported_languages(&self) -> Vec<String>{
        vec!["en".to_string()]
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn id_is_english(){
        let analyzer=EnglishMorphologyAnalyzer::new();
        assert_eq!(analyzer.id(), "english");
    }
    #[test]
    fn analyze_with_prefix(){
        let analyzer=EnglishMorphologyAnalyzer::new();
        let morph=analyzer.analyze("unhappy").expect("analyze ok");
        assert_eq!(morph.prefix, Some("un".to_string()));
        assert_eq!(morph.root, Some("happy".to_string()));
        assert!(morph.suffix.is_none());
        assert_eq!(morph.components, vec!["un".to_string(), "happy".to_string()]);
    }
    #[test]
    fn analyze_with_suffix(){
        let analyzer=EnglishMorphologyAnalyzer::new();
        let morph=analyzer.analyze("running").expect("analyze ok");
        assert!(morph.prefix.is_none());
        assert_eq!(morph.root, Some("runn".to_string()));
        assert_eq!(morph.suffix, Some("ing".to_string()));
        assert_eq!(morph.components, vec!["runn".to_string(), "ing".to_string()]);
    }
    #[test]
    fn analyze_with_both_prefix_and_suffix(){
        let analyzer=EnglishMorphologyAnalyzer::new();
        let morph=analyzer.analyze("unhappiness").expect("analyze ok");
        assert_eq!(morph.prefix, Some("un".to_string()));
        assert_eq!(morph.root, Some("happi".to_string()));
        assert_eq!(morph.suffix, Some("ness".to_string()));
        assert_eq!(
            morph.components,
            vec!["un".to_string(), "happi".to_string(), "ness".to_string()]
        );
    }
    #[test]
    fn analyze_with_neither_prefix_nor_suffix(){
        let analyzer=EnglishMorphologyAnalyzer::new();
        let morph=analyzer.analyze("happy").expect("analyze ok");
        assert!(morph.prefix.is_none());
        assert_eq!(morph.root, Some("happy".to_string()));
        assert!(morph.suffix.is_none());
        assert_eq!(morph.components, vec!["happy".to_string()]);
    }
    #[test]
    fn analyze_lowercases_input(){
        let analyzer=EnglishMorphologyAnalyzer::new();
        let morph=analyzer.analyze("UNHAPPY").expect("analyze ok");
        assert_eq!(morph.prefix, Some("un".to_string()));
        assert_eq!(morph.root, Some("happy".to_string()));
    }
    #[test]
    fn analyze_empty_word_returns_empty_root(){
        let analyzer=EnglishMorphologyAnalyzer::new();
        let morph=analyzer.analyze("").expect("analyze ok");
        assert!(morph.prefix.is_none());
        assert_eq!(morph.root, Some("".to_string()));
        assert!(morph.suffix.is_none());
        assert_eq!(morph.components, vec!["".to_string()]);
    }
    #[test]
    fn analyze_does_not_strip_entire_word(){
        let analyzer=EnglishMorphologyAnalyzer::new();
        // "ing" is a suffix but the word "ing" should not be stripped to empty.
        let morph=analyzer.analyze("ing").expect("analyze ok");
        assert!(morph.prefix.is_none());
        assert_eq!(morph.root, Some("ing".to_string()));
        assert!(morph.suffix.is_none());
    }
    #[test]
    fn lemmatize_running_to_run(){
        let analyzer=EnglishMorphologyAnalyzer::new();
        let lemma=analyzer.lemmatize("running").expect("lemmatize ok");
        assert_eq!(lemma, "run");
    }
    #[test]
    fn lemmatize_cats_to_cat(){
        let analyzer=EnglishMorphologyAnalyzer::new();
        let lemma=analyzer.lemmatize("cats").expect("lemmatize ok");
        assert_eq!(lemma, "cat");
    }
    #[test]
    fn lemmatize_happily_to_happy(){
        let analyzer=EnglishMorphologyAnalyzer::new();
        let lemma=analyzer.lemmatize("happily").expect("lemmatize ok");
        assert_eq!(lemma, "happy");
    }
    #[test]
    fn lemmatize_carried_to_carry(){
        let analyzer=EnglishMorphologyAnalyzer::new();
        let lemma=analyzer.lemmatize("carried").expect("lemmatize ok");
        assert_eq!(lemma, "carry");
    }
    #[test]
    fn lemmatize_faster_to_fast(){
        let analyzer=EnglishMorphologyAnalyzer::new();
        let lemma=analyzer.lemmatize("faster").expect("lemmatize ok");
        assert_eq!(lemma, "fast");
    }
    #[test]
    fn lemmatize_easier_to_easy(){
        let analyzer=EnglishMorphologyAnalyzer::new();
        let lemma=analyzer.lemmatize("easier").expect("lemmatize ok");
        assert_eq!(lemma, "easy");
    }
    #[test]
    fn lemmatize_unknown_word_returns_lowercase(){
        let analyzer=EnglishMorphologyAnalyzer::new();
        let lemma=analyzer.lemmatize("xyz").expect("lemmatize ok");
        assert_eq!(lemma, "xyz");
    }
    #[test]
    fn lemmatize_empty_string_returns_empty(){
        let analyzer=EnglishMorphologyAnalyzer::new();
        let lemma=analyzer.lemmatize("").expect("lemmatize ok");
        assert_eq!(lemma, "");
    }
    #[test]
    fn lemmatize_stopped_to_stop(){
        let analyzer=EnglishMorphologyAnalyzer::new();
        let lemma=analyzer.lemmatize("stopped").expect("lemmatize ok");
        assert_eq!(lemma, "stop");
    }
    #[test]
    fn lemmatize_preserves_case_insensitivity(){
        let analyzer=EnglishMorphologyAnalyzer::new();
        let lemma=analyzer.lemmatize("RUNNING").expect("lemmatize ok");
        assert_eq!(lemma, "run");
    }
    #[test]
    fn supported_languages_returns_en(){
        let analyzer=EnglishMorphologyAnalyzer::new();
        assert_eq!(analyzer.supported_languages(), vec!["en".to_string()]);
    }
    #[test]
    fn analyzer_is_object_safe(){
        let analyzer: Box<dyn MorphologyAnalyzer>=Box::new(EnglishMorphologyAnalyzer::new());
        assert_eq!(analyzer.id(), "english");
        let morph=analyzer.analyze("unhappiness").expect("analyze ok");
        assert_eq!(morph.prefix, Some("un".to_string()));
        assert_eq!(analyzer.supported_languages(), vec!["en".to_string()]);
    }
}
