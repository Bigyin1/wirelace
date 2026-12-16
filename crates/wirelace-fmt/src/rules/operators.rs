//! Select operators on the outer spine of a single expression. Each selected
//! token keeps its syntax role through line breaking and table layout.

use rustc_hash::FxHashMap;
use wirelace_syntax::{
    SyntaxKind, SyntaxKind::*, SyntaxNode, SyntaxToken, significant_child_tokens,
    significant_tokens,
};

use crate::align::{Column, Operator, Slice};
use crate::doc::Doc;

#[derive(Default)]
pub(super) struct Marks {
    tokens: FxHashMap<usize, Column>,
    arrays: FxHashMap<(String, Vec<bool>), u32>,
}

fn decimal(node: SyntaxNode) -> Option<SyntaxToken> {
    let mut tokens = significant_child_tokens(&node);
    let token = tokens.next()?;
    (node.kind() == LITERAL_EXPR
        && tokens.next().is_none()
        && token.kind() == INT_LITERAL
        && token.text().bytes().all(|b| b.is_ascii_digit()))
    .then_some(token)
}

// Normalize spaces around dots. Indexing inside the path, scoped names,
// calls and macro expansions cannot be identified by their final field.
fn path(node: &SyntaxNode) -> Option<String> {
    if !matches!(node.kind(), NAME_REF | FIELD_EXPR) {
        return None;
    }
    let mut tokens = significant_tokens(node);
    let mut name = tokens
        .next()
        .filter(|t| t.kind() == IDENT)?
        .text()
        .to_owned();
    while let Some(dot) = tokens.next() {
        if dot.kind() != DOT {
            return None;
        }
        name.push('.');
        name.push_str(tokens.next().filter(|t| t.kind() == IDENT)?.text());
    }
    Some(name)
}

fn simple_operand(node: &SyntaxNode) -> bool {
    match node.kind() {
        NAME_REF | FIELD_EXPR => path(node).is_some(),
        LITERAL_EXPR => significant_child_tokens(node).next().is_some_and(|t| {
            matches!(
                t.kind(),
                INT_LITERAL | BASED_LITERAL | UNBASED_UNSIZED_LITERAL
            )
        }),
        _ => false,
    }
}

impl Marks {
    pub(super) fn token(&self, at: usize, token: Doc) -> Doc {
        match self.tokens.get(&at) {
            Some(&column) => Doc::concat([Doc::Mark(column), token]),
            None => token,
        }
    }

    fn mark(&mut self, token: &SyntaxToken, column: Column) {
        self.tokens
            .insert(token.text_range().start().into(), column);
    }

    pub(super) fn row(&mut self, node: &SyntaxNode, options: &crate::Options) -> bool {
        let start = self.tokens.len();
        match node.kind() {
            CONTINUOUS_ASSIGN | EXPR_STMT => {
                // A loop inside a case arm can put its header and body in the
                // same row. Its header already owns the declaration columns.
                if node.parent().is_some_and(|n| {
                    matches!(
                        n.kind(),
                        FOR_STMT | FOREACH_STMT | WHILE_STMT | REPEAT_STMT | FOREVER_STMT
                    )
                }) {
                    return false;
                }
                if let Some(assignment) = only(node, ASSIGNMENT)
                    && let [lhs, rhs] = &assignment.children().collect::<Vec<_>>()[..]
                    && lhs.kind() != VERBATIM
                {
                    if options.align_indices {
                        self.indices(lhs, Column::TargetIndex);
                        self.indices(rhs, Column::ValueIndex);
                    }
                    if options.align_operators {
                        self.slice(lhs, Column::TargetSlice);
                        self.slice(rhs, Column::ValueSlice);
                        self.expression(rhs, Column::Binary, true);
                    }
                }
            }
            // Only a literal named connection exposes its value. A standalone
            // macro may supply several ports, or no ports at all.
            ARG if super::is_connection(node)
                && significant_child_tokens(node)
                    .next()
                    .is_some_and(|t| t.kind() == DOT) =>
            {
                if let Some(value) = node
                    .last_child()
                    .filter(|n| n.kind() == PAREN_EXPR)
                    .and_then(|n| n.first_child())
                {
                    if options.align_indices {
                        self.indices(&value, Column::ValueIndex);
                    }
                    if options.align_operators {
                        self.expression(&value, Column::Binary, false);
                    }
                }
            }
            VAR_DECL | PARAM_DECL => {
                if let Some(decl) = only(node, DECLARATOR)
                    && let Some(eq) = significant_child_tokens(&decl).find(|t| t.kind() == EQ)
                    && let Some(value) = decl.last_child()
                    && value.text_range().start() >= eq.text_range().end()
                {
                    if options.align_indices
                        && let Some(id) = self.indices(&value, Column::ValueIndex)
                        && node.kind() == VAR_DECL
                    {
                        self.mark(&eq, Column::IndexInitializer(id));
                    }
                    if options.align_operators
                        && let Some(shape) =
                            self.expression(&value, Column::Binary, node.kind() == PARAM_DECL)
                        && node.kind() == VAR_DECL
                    {
                        self.mark(&eq, Column::Initializer(shape));
                    }
                }
            }
            _ if !options.align_operators => return false,
            IMMEDIATE_ASSERTION => {
                if let [keyword, condition, otherwise, fail] =
                    super::significant_children(node).as_slice()
                    && keyword.kind() == ASSERT_KW
                    && condition.kind() == PAREN_EXPR
                    && let Some(otherwise) = otherwise.as_token()
                    && otherwise.kind() == ELSE_KW
                    && fail.kind() == EXPR_STMT
                    && let Some(expr) = condition.as_node().and_then(|n| n.first_child())
                    && let Some(shape) = self.expression(&expr, Column::Condition, false)
                {
                    self.mark(otherwise, Column::AssertionElse(shape));
                }
            }
            ENUM_VARIANT => {
                if let Some(value) = node.last_child() {
                    self.expression(&value, Column::Binary, false);
                }
            }
            PAREN_EXPR => {
                if let Some(condition) = node.first_child() {
                    self.expression(&condition, Column::Condition, false);
                }
            }
            _ => return false,
        }
        self.tokens.len() > start
    }

    // Only direct references such as lanes[3][15:8] qualify. Match the entire
    // path before emitting any marks, so a symbolic dimension breaks the run.
    fn indices(&mut self, value: &SyntaxNode, column: fn(u16, u32) -> Column) -> Option<u32> {
        if value.kind() != INDEX_EXPR {
            return None;
        }
        let mut current = value.clone();
        let mut dimensions = Vec::new();
        while current.kind() == INDEX_EXPR {
            let mut children = current.children();
            let base = children.next()?;
            let first = decimal(children.next()?)?;
            let second = match children.next() {
                Some(bound) if significant_child_tokens(&current).any(|t| t.kind() == COLON) => {
                    Some(decimal(bound)?)
                }
                Some(_) => return None,
                None => None,
            };
            if children.next().is_some() {
                return None;
            }
            dimensions.push((first, second));
            current = base;
        }
        let name = path(&current)?;
        let shape = dimensions
            .iter()
            .map(|(_, b)| b.is_some())
            .collect::<Vec<_>>();
        let next = self.arrays.len() as u32;
        let id = *self.arrays.entry((name, shape)).or_insert(next);
        for (i, (a, b)) in dimensions.into_iter().rev().enumerate() {
            let Ok(slot) = u16::try_from(i * 2) else {
                break;
            };
            self.mark(&a, column(slot, id));
            if let Some(b) = b {
                self.mark(&b, column(slot + 1, id));
            }
        }
        Some(id)
    }

    // Accept a single part-select, also as the sole index in lut[data[i +: N]].
    // In particular, do not search through arithmetic, calls or concatenations.
    fn slice(&mut self, value: &SyntaxNode, column: fn(Slice) -> Column) {
        if value.kind() != INDEX_EXPR {
            return;
        }
        let mut children = value.children().skip(1);
        let index = children
            .next()
            .filter(|n| n.kind() == INDEX_EXPR && children.next().is_none());
        let lookup = index.is_some();
        let select = index.as_ref().unwrap_or(value);
        if let Some(token) =
            significant_child_tokens(select).find(|t| matches!(t.kind(), PLUS_COLON | MINUS_COLON))
        {
            let dimensions = std::iter::successors(Some(select.clone()), SyntaxNode::first_child)
                .take_while(|n| n.kind() == INDEX_EXPR)
                .count();
            if let Ok(dimensions) = u16::try_from(dimensions) {
                self.mark(
                    &token,
                    column(Slice {
                        kind: token.kind(),
                        dimensions,
                        lookup,
                    }),
                );
            }
        }
    }

    fn expression(
        &mut self,
        value: &SyntaxNode,
        column: fn(Operator) -> Column,
        arithmetic: bool,
    ) -> Option<Operator> {
        // A single, identical wrapper is part of the column key.
        let (value, wrapper) = match value.kind() {
            PAREN_EXPR => (value.first_child()?, Some(PAREN_EXPR)),
            UNARY_EXPR => {
                let op = significant_child_tokens(value).next()?.kind();
                if !matches!(
                    op,
                    BANG | TILDE
                        | PIPE
                        | AMP
                        | CARET
                        | TILDE_AMP
                        | TILDE_PIPE
                        | TILDE_CARET
                        | CARET_TILDE
                ) {
                    return None;
                }
                let paren = value.first_child().filter(|n| n.kind() == PAREN_EXPR)?;
                (paren.first_child()?, Some(op))
            }
            BIN_EXPR => (value.clone(), None),
            _ => return None,
        };
        if value.kind() != BIN_EXPR {
            return None;
        }
        let kind = super::expr::operator(&value)?;
        // The wrapping rule treats subtraction like addition and division
        // like multiplication. Adjacent rows need the exact operator.
        if arithmetic && wrapper.is_none() && matches!(kind, PLUS | STAR | LT_LT | GT_GT) {
            let (lhs, token, rhs) = super::expr::link(&value);
            if !matches!(token.kind(), PLUS | MINUS | STAR | LT_LT | GT_GT)
                || !simple_operand(&lhs)
                || !simple_operand(&rhs)
            {
                return None;
            }
            let shape = Operator {
                kind: token.kind(),
                wrapper,
                count: 1,
                position: 0,
            };
            self.mark(&token, column(shape));
            return Some(shape);
        }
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
        let mut expr = value;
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
            wrapper,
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
