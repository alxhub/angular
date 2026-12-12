//! The kinds of synthetic comments a type check block carries (upstream `typecheck/comments.ts`).
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/typecheck/comments.ts

/// Used to identify what type the comment is (upstream `CommentTriviaType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommentTriviaType {
    Diagnostic,
    ExpressionTypeIdentifier,
}

impl CommentTriviaType {
    pub fn as_str(self) -> &'static str {
        match self {
            CommentTriviaType::Diagnostic => "D",
            CommentTriviaType::ExpressionTypeIdentifier => "T",
        }
    }
}

/// Identifies what the TCB expression is for, for example a directive declaration (upstream
/// `ExpressionIdentifier`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpressionIdentifier {
    Directive,
    HostDirective,
    ComponentCompletion,
    EventParameter,
    VariableAsExpression,
}

impl ExpressionIdentifier {
    pub fn as_str(self) -> &'static str {
        match self {
            ExpressionIdentifier::Directive => "DIR",
            ExpressionIdentifier::HostDirective => "HOSTDIR",
            ExpressionIdentifier::ComponentCompletion => "COMPCOMP",
            ExpressionIdentifier::EventParameter => "EP",
            ExpressionIdentifier::VariableAsExpression => "VAE",
        }
    }
}
