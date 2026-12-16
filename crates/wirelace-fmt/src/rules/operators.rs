//! Select operators on the outer spine of a single expression. Each selected
//! token keeps its syntax role through line breaking and table layout.

use rustc_hash::FxHashMap;
use wirelace_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, significant_child_tokens,
};

use crate::align::{Column, Operator};
use crate::doc::Doc;

#[derive(Default)]
pub(super) struct Marks(FxHashMap<usize, Column>);

impl Marks {
    pub(super) fn token(&self, at: usize, token: Doc) -> Doc {
        match self.0.get(&at) {
            Some(&column) => Doc::concat([Doc::Mark(column), token]),
            None => token,
        }
    }

    fn mark(&mut self, token: &SyntaxToken, column: Column) {
        self.0.insert(token.text_range().start().into(), column);
    }

    pub(super) fn row(&mut self, node: &SyntaxNode) -> bool {
        let start = self.0.len();
        match node.kind() {
            CONTINUOUS_ASSIGN | EXPR_STMT => {
                if let Some(assignment) = only(node, ASSIGNMENT)
                    && let [lhs, rhs] = &assignment.children().collect::<Vec<_>>()[..]
                    && lhs.kind() != VERBATIM
                {
                    self.expression(rhs, Column::Binary);
                }
            }
            VAR_DECL | PARAM_DECL => {
                if let Some(decl) = only(node, DECLARATOR)
                    && let Some(eq) = significant_child_tokens(&decl).find(|t| t.kind() == EQ)
                    && let Some(value) = decl.last_child()
                    && value.text_range().start() >= eq.text_range().end()
                {
                    let shape = self.expression(&value, Column::Binary);
                    if node.kind() == VAR_DECL
                        && let Some(shape) = shape
                    {
                        self.mark(&eq, Column::Initializer(shape));
                    }
                }
            }
            ENUM_VARIANT => {
                if let Some(value) = node.last_child() {
                    self.expression(&value, Column::Binary);
                }
            }
            PAREN_EXPR => {
                if let Some(condition) = node.first_child() {
                    self.expression(&condition, Column::Condition);
                }
            }
            _ => return false,
        }
        self.0.len() > start
    }

    fn expression(
        &mut self,
        value: &SyntaxNode,
        column: fn(Operator) -> Column,
    ) -> Option<Operator> {
        if value.kind() != BIN_EXPR {
            return None;
        }
        let kind = super::expr::operator(value)?;
        if !matches!(
            kind,
            AMP_AMP
                | PIPE_PIPE
                | AMP
                | PIPE
                | CARET
                | EQ_EQ
                | BANG_EQ
                | EQ_EQ_EQ
                | BANG_EQ_EQ
                | LT
                | GT
                | LT_EQ
                | GT_EQ
        ) {
            return None;
        }
        // The parser associates these operators to the left. Never walk into
        // a nested operand, a call, or the inside of a part-select.
        let mut tokens = Vec::new();
        let mut expr = value.clone();
        loop {
            let (left, token, _) = super::expr::link(&expr);
            tokens.push(token);
            if left.kind() != BIN_EXPR || super::expr::operator(&left) != Some(kind) {
                break;
            }
            expr = left;
        }
        let shape = Operator {
            kind,
            count: u16::try_from(tokens.len()).ok()?,
            position: 0,
        };
        for (i, token) in tokens.iter().rev().enumerate() {
            self.mark(
                token,
                column(Operator {
                    position: i as u16,
                    ..shape
                }),
            );
        }
        Some(shape)
    }
}

fn only(node: &SyntaxNode, kind: SyntaxKind) -> Option<SyntaxNode> {
    let mut matching = node.children().filter(|n| n.kind() == kind);
    let first = matching.next()?;
    matching.next().is_none().then_some(first)
}
