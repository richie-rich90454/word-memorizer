//! Dictionary engine implementations (PLAN.md §4.3, §11; AGENTS.md §5.2).
//!
//! This module bundles the default [`DictionaryService`]
//! ([`CompositeDictionary`]) and the bundled [`DictionaryEngine`] sources
//! (WordNet, ECDICT, CC-CEDICT). Plugins extend lookup by pushing additional
//! [`DictionaryEngine`] trait objects into the composite.
pub mod composite;
pub use composite::*;
pub mod wordnet;
pub use wordnet::*;
pub mod ecdict;
pub use ecdict::*;
pub mod ccedict;
pub use ccedict::*;
