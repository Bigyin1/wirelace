use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum InstanceCommas {
    Auto,
    Leading,
    Trailing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum InstanceAlignment {
    Both,
    Open,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum InferRegions {
    Attribute,
    Always,
    Never,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum RegionAlignment {
    Siblings,
    Local,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SingleStatement {
    Preserve,
    Expand,
    Compact,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CaseAlignment {
    None,
    Body,
    Colon,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum TernaryAlignment {
    None,
    Question,
    Both,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ListLayout {
    Compact,
    Preserve,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum PatternAlignment {
    Value,
    Colon,
    None,
}

/// What a project may set about the layout [`crate::format()`] writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct Options {
    /// The columns a line may take.
    pub width: usize,
    /// The spaces of one level of indentation.
    pub indent: usize,
    /// Base padding limit per column. Signal and ANSI port declarations
    /// allow twice this much, except for a default's `=`. Inside comment
    /// regions, packed ranges do not count towards name padding. Trailing comments
    /// and named connections are exempt. Zero disables optional padding in
    /// the columns subject to this limit.
    pub max_pad: usize,
    /// Optional override for multiline expressions, case items and value columns.
    pub expression_max_pad: Option<usize>,
    /// Placement of movable commas in named parameter and port connections.
    pub instance_commas: InstanceCommas,
    /// Which parentheses to align for named connections.
    pub instance_alignment: InstanceAlignment,
    /// Include empty connections in the closing parenthesis column.
    pub pad_empty_connections: bool,
    /// Align trailing semicolons on signal declarations.
    pub align_semicolons: bool,
    /// Align trailing commas on ANSI port declarations.
    pub align_port_commas: bool,
    /// Align trailing commas in module parameter declarations.
    pub align_parameter_commas: bool,
    /// Align trailing commas of assignment pattern entries.
    pub align_pattern_commas: bool,
    /// When indentation under ordinary comments starts a region.
    pub infer_regions: InferRegions,
    /// Share alignment across sibling regions or keep it local.
    pub region_alignment: RegionAlignment,
    /// Placement of a single statement after a conditional or loop.
    pub single_statement: SingleStatement,
    /// Align one-line case items by body or colon.
    pub case_alignment: CaseAlignment,
    /// Align ternary operators in multiline chains.
    pub ternary_alignment: TernaryAlignment,
    /// Align matching binary operators across adjacent single-line rows.
    pub align_operators: bool,
    /// Right-align decimal indices on repeated references to the same array.
    pub align_indices: bool,
    /// Apply declaration columns to simple record members.
    pub align_struct_members: bool,
    /// Align commas on simple modport rows.
    pub align_modport_commas: bool,
    /// Maximum additional spaces before a closing connection parenthesis.
    pub instance_close_max_pad: Option<usize>,
    /// Align single ternaries in assignments, case arms and named connections.
    pub inline_ternary_alignment: TernaryAlignment,
    /// Line breaks in concatenations.
    pub concat_layout: ListLayout,
    /// Line breaks in assignment patterns.
    pub pattern_layout: ListLayout,
    /// Column to align in keyed assignment patterns.
    pub pattern_alignment: PatternAlignment,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            width: 100,
            indent: 2,
            max_pad: 12,
            expression_max_pad: None,
            instance_commas: InstanceCommas::Auto,
            instance_alignment: InstanceAlignment::Both,
            pad_empty_connections: true,
            align_semicolons: true,
            align_port_commas: true,
            align_parameter_commas: false,
            align_pattern_commas: false,
            infer_regions: InferRegions::Attribute,
            region_alignment: RegionAlignment::Siblings,
            single_statement: SingleStatement::Preserve,
            case_alignment: CaseAlignment::None,
            align_operators: false,
            align_indices: true,
            align_struct_members: true,
            align_modport_commas: true,
            instance_close_max_pad: None,
            inline_ternary_alignment: TernaryAlignment::Both,
            ternary_alignment: TernaryAlignment::None,
            concat_layout: ListLayout::Compact,
            pattern_layout: ListLayout::Compact,
            pattern_alignment: PatternAlignment::Value,
        }
    }
}

impl Options {
    pub(crate) fn case_expressions(&self) -> bool {
        self.align_operators
            || self.align_indices
            || self.inline_ternary_alignment != TernaryAlignment::None
    }

    pub(crate) fn expression_pad(&self) -> usize {
        self.expression_max_pad.unwrap_or(self.max_pad)
    }
}
