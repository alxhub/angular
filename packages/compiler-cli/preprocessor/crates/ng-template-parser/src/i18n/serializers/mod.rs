//! The message file formats, mirroring Angular's `i18n/serializers`.
//!
//! The placeholder registry of `serializers/placeholder.ts` lives in [`super::placeholder`].

pub mod serializer;
pub mod xliff;
pub mod xliff2;
pub mod xmb;
pub mod xml_helper;

pub use serializer::{PlaceholderMapper, Serializer, SimplePlaceholderMapper};
pub use xliff::Xliff;
pub use xliff2::Xliff2;
pub use xmb::Xmb;
