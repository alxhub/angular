//! Tokens produced by the HTML lexer.
//!
//! Port of `@angular/compiler/src/ml_parser/tokens.ts`. Upstream declares one interface per token
//! kind, all sharing `TokenBase { type, parts, sourceSpan }` and differing only in the shape of
//! `parts`; here they are a single [`Token`] struct whose `parts` follow the upstream tuple of its
//! [`TokenType`]:
//!
//! | type                                               | parts                                     |
//! | -------------------------------------------------- | ----------------------------------------- |
//! | `TagOpenStart`, `TagClose`, `IncompleteTagOpen`    | `[prefix, name]`                          |
//! | `Text`, `EscapableRawText`, `RawText`              | `[text]`                                  |
//! | `Interpolation`, `AttrValueInterpolation`          | `[startMarker, expression, endMarker?]`   |
//! | `EncodedEntity`                                    | `[decoded, encoded]`                      |
//! | `InElementComment`                                 | `[content, "single" \| "multi"]`          |
//! | `AttrName`                                         | `[prefix, name]`                          |
//! | `AttrQuote`                                        | `[quote]`                                 |
//! | `AttrValueText`                                    | `[value]`                                 |
//! | `DocType`, `ProcessingInstruction`                 | `[content]`                               |
//! | `ExpansionCaseValue`                               | `[value]`                                 |
//! | `BlockParameter`                                   | `[expression]`                            |
//! | `BlockOpenStart`, `IncompleteBlockOpen`            | `[name]`                                  |
//! | `LetStart`, `IncompleteLet`                        | `[name]`                                  |
//! | `LetValue`                                         | `[value]`                                 |
//! | `ComponentOpenStart`, `ComponentClose`, `IncompleteComponentOpen` | `[componentName, prefix, tagName]` |
//! | `DirectiveName`                                    | `[name]`                                  |
//! | every other type                                   | `[]`                                      |

use crate::expression_parser::InterpolatedToken;
use crate::parse_util::ParseSourceSpan;

/// Upstream `TokenType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TokenType {
    TagOpenStart,
    TagOpenEnd,
    TagOpenEndVoid,
    TagClose,
    IncompleteTagOpen,
    Text,
    EscapableRawText,
    RawText,
    Interpolation,
    EncodedEntity,
    CommentStart,
    CommentEnd,
    InElementComment,
    CdataStart,
    CdataEnd,
    AttrName,
    AttrQuote,
    AttrValueText,
    AttrValueInterpolation,
    DocType,
    ExpansionFormStart,
    ExpansionCaseValue,
    ExpansionCaseExpStart,
    ExpansionCaseExpEnd,
    ExpansionFormEnd,
    BlockOpenStart,
    BlockOpenEnd,
    BlockClose,
    BlockParameter,
    IncompleteBlockOpen,
    LetStart,
    LetValue,
    LetEnd,
    IncompleteLet,
    ComponentOpenStart,
    ComponentOpenEnd,
    ComponentOpenEndVoid,
    ComponentClose,
    IncompleteComponentOpen,
    DirectiveName,
    DirectiveOpen,
    DirectiveClose,
    ProcessingInstruction,
    Eof,
}

/// Upstream `Token` (`TokenBase` and its per-type subtypes).
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub type_: TokenType,
    pub parts: Vec<String>,
    pub source_span: ParseSourceSpan,
}

impl Token {
    pub fn new(type_: TokenType, parts: Vec<String>, source_span: ParseSourceSpan) -> Self {
        Self {
            type_,
            parts,
            source_span,
        }
    }
}

/// Upstream `InterpolatedTextToken` (`TextToken | InterpolationToken | EncodedEntityToken`): the
/// tokens of an `html.Text` node.
pub type InterpolatedTextToken = Token;

/// Upstream `InterpolatedAttributeToken` (`AttributeValueTextToken |
/// AttributeValueInterpolationToken | EncodedEntityToken`): the tokens of an attribute value.
pub type InterpolatedAttributeToken = Token;

impl InterpolatedToken for Token {
    fn is_encoded_entity(&self) -> bool {
        self.type_ == TokenType::EncodedEntity
    }

    fn parts(&self) -> &[String] {
        &self.parts
    }

    fn source_span(&self) -> &ParseSourceSpan {
        &self.source_span
    }
}
