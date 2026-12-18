//! Inline formatter controls and conditionals under section headings.
use super::{InferRegions, Options, formatted};

#[test]
fn conditional_group_follows_the_heading_and_stops_before_the_next_row() {
    let source = "module m;
  // ----- some
      `ifdef MACRO
          logic some;
      `else
          some_module inst (.data_i(data));
      `endif
  logic next;
endmodule";
    let expected = "module m;
  // ----- some
    `ifdef MACRO
      logic some;
    `else
      some_module inst (
        .data_i (data)
      );
    `endif
  logic next;
endmodule
";
    for marker in ["// wirelace: regions\n", "(* wirelace_regions *)\n"] {
        let input = format!("{marker}{source}");
        assert_eq!(
            formatted(&input, Options::default()),
            format!("{marker}{expected}")
        );
        let disabled = formatted(
            &input,
            Options {
                infer_regions: InferRegions::Never,
                ..Options::default()
            },
        );
        assert!(
            disabled.contains("\n`ifdef MACRO\n  logic some;"),
            "{disabled}"
        );
    }
    assert_eq!(
        formatted(
            source,
            Options {
                infer_regions: InferRegions::Always,
                ..Options::default()
            }
        ),
        expected
    );
    assert!(formatted(source, Options::default()).contains("\n`ifdef MACRO\n  logic some;"));
}

#[test]
fn nested_branches_have_independent_headings_and_empty_arms() {
    let input = "module m;
// > Modes
`ifndef A
`ifdef B
// > Flags
logic x;
`else
`endif
`elsif C
logic c;
`else
logic d;
`endif
`ifdef UNRELATED
logic z;
`endif
endmodule";
    let out = formatted(
        input,
        Options {
            indent: 4,
            infer_regions: InferRegions::Never,
            ..Options::default()
        },
    );
    assert!(out.contains("    // > Modes\n        `ifndef A\n            `ifdef B\n                // > Flags\n                    logic x;\n            `else\n            `endif\n        `elsif C\n            logic c;\n        `else\n            logic d;\n        `endif\n`ifdef UNRELATED\n    logic z;\n`endif"),"{out}");
}

#[test]
fn region_comment_applies_to_the_file_and_respects_existing_tabs() {
    let src = "// licence
// wirelace: regions
`timescale 1ns/1ps
interface bus;
\t// Channels
\t\t`ifdef READ
\t\t\tlogic rd;
\t\t`endif
endinterface
module m;
  // Signals
    logic busy;
endmodule";
    let out = formatted(&src.replace('\n', "\r\n"), Options::default());
    assert!(
        out.contains("// Channels\r\n    `ifdef READ\r\n      logic rd;\r\n    `endif"),
        "{out}"
    );
    assert!(out.contains("// Signals\r\n    logic busy;"), "{out}");
}

#[test]
fn skip_preserves_one_item_including_a_hand_aligned_condition() {
    let src = "// wirelace: regions
module m;
// wirelace: skip
assign  a=   b;
assign c=d;
always_comb begin
// wirelace: skip
if (( a && b      ) ||
    (      c && d ))  q=0;
if (w) q=1;
end
endmodule";
    let out = formatted(src, Options::default());
    assert!(
        out.contains("  // wirelace: skip\n  assign  a=   b;\n  assign c = d;"),
        "{out}"
    );
    assert!(out.contains("    // wirelace: skip\n    if (( a && b      ) ||\n        (      c && d ))  q=0;\n    if (w) q = 1;"),"{out}");
}

#[test]
fn strings_trailing_comments_and_similar_text_are_not_commands() {
    let src = "// wirelace: regions in this file
module m; // wirelace: regions
string s=\"// wirelace: regions\";
// wirelace: regions
// Group
    logic x;
// wirelace: skip this
assign   a= b; // wirelace: skip
assign   c= d;
// wirelace: skip

assign   e=f;
endmodule";
    let out = formatted(src, Options::default());
    for row in [
        "// Group\n  logic ",
        "assign a = b;",
        "assign c = d;",
        "assign e = f;",
    ] {
        assert!(out.contains(row), "{out}");
    }
}
