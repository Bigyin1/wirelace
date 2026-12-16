//! Optional operator alignment only relates adjacent, compatible rows.
use wirelace_fmt::{CaseAlignment, Options, format};
use wirelace_parse::SyntaxTree;

fn options() -> Options {
    Options {
        align_operators: true,
        case_alignment: CaseAlignment::Body,
        ..Options::default()
    }
}

fn layout(source: &str, options: Options) -> String {
    let run = |s| format(&SyntaxTree::parse("test.sv", s), &options).unwrap();
    let first = run(source.to_owned());
    assert_eq!(first, run(first.clone()), "second pass changed {source}");
    first
}

fn columns(text: &str, op: &str) -> Vec<Vec<usize>> {
    text.lines()
        .filter(|l| l.contains(op))
        .map(|l| l.match_indices(op).map(|(i, _)| i).collect())
        .collect()
}

#[test]
fn matching_outer_chains_only() {
    let src = "module m;
assign a = aaa && ccc;
assign b = aaaa && ccc;
assign c = (aaaa && ccc) || qqqq;
assign d = abcdef && a && b;
assign e = z && longer && y;
assign f = k && v;
endmodule";
    let out = layout(src, options());
    assert!(out.contains("assign a = aaa  && ccc;\n  assign b = aaaa && ccc;\n  assign c = (aaaa && ccc) || qqqq;"),"{out}");
    assert!(out.contains("assign f = k && v;"), "{out}");
    let cols = columns(&out, "&&");
    assert_eq!(cols[3], cols[4], "{out}");
    assert!(layout(src, Options::default()).contains("a = aaa && ccc;"));
}

#[test]
fn operator_kind_and_operand_count_are_part_of_the_key() {
    for op in [
        "&&", "||", "&", "|", "^", "==", "!=", "===", "!==", "<", "<=", ">", ">=",
    ] {
        let src = format!("module m;assign x=a {op} b;assign y=wide {op} c;endmodule");
        let text = layout(&src, options());
        assert!(text.contains(&format!("x = a    {op} b;")), "{text}");
    }
    for rhs in [
        "longer || a",
        "longer && a && b",
        "(longer && a) || b",
        "f(longer && a)",
        "longer && a ? b : c",
        "longer + a",
        "longer << a",
    ] {
        let src = format!("module m;assign x=a && b;assign y={rhs};endmodule");
        let text = layout(&src, options());
        assert!(text.contains("x = a && b;"), "{text}");
    }
}

#[test]
fn boundaries_skip_and_non_ascii_tokens() {
    for gap in [
        "\n",
        "// heading\n",
        "assign c = k || v;\n",
        "(* wirelace_skip *) assign c=x    && y;\n",
        "`ifdef X\n`endif\n",
        "`REGISTER(a,b)\n",
        "assign c=wide &&\n b;\n",
        "assign с = (aaaa && ccc) || qqqq;\n",
    ] {
        let src = format!("module m;\nassign a=x && y;\n{gap}assign b=long_input && y;\nendmodule");
        let text = layout(&src, options());
        assert!(text.contains("a = x && y;"), "{text}");
    }
}

#[test]
fn conditions_bodies_and_case_items_use_separate_columns() {
    let src = "module m;always_comb begin
if (a && b) q = short | valid;
if (long_name && c) data = longer | valid;
case (sel)
0: a = x & mask;
10: word = wide & mask;
default: word = '0;
endcase
end endmodule";
    let text = layout(src, options());
    assert!(
        text.contains("if (a         && b) q    = short  | valid;"),
        "{text}"
    );
    assert!(text.contains("0:       a    = x    & mask;"), "{text}");
    assert!(text.contains("10:      word = wide & mask;"), "{text}");
}

#[test]
fn enum_constants_and_initializers() {
    let text = layout(
        "module m;
bit a = cfg.x & cfg.f & n > 8;
bit long_name = cfg.longer & cfg.g & n > 16;
localparam int A = a | b;
localparam int B = wide | c;
typedef enum bit [3:0] {AA = x ^ b, BB = wide ^ c} t;
endmodule",
        options(),
    );
    for op in ["&", "|", "^"] {
        let rows = columns(&text, op);
        assert_eq!(rows.len(), 2, "{text}");
        assert_eq!(rows[0], rows[1], "{text}");
    }
    assert!(text.contains("bit a         = cfg.x      &"), "{text}");
}

#[test]
fn width_and_expression_limits() {
    let src = "module m;\nassign a=x && long_input_signal;\nassign b=wide && y;\nendmodule";
    for pad in [0, 2, 3] {
        let text = layout(
            src,
            Options {
                expression_max_pad: Some(pad),
                ..options()
            },
        );
        assert_eq!(text.contains("a = x    &&"), pad == 3, "{text}");
    }
    let natural = layout(src, Options::default());
    let width = natural.lines().map(str::len).max().unwrap();
    for w in [width, width + 1, width + 2, width + 3] {
        let text = layout(
            src,
            Options {
                width: w,
                ..options()
            },
        );
        assert!(text.lines().all(|l| l.len() <= w), "{text}");
        assert_eq!(text.contains("a = x    &&"), w == width + 3, "{text}");
    }
}

#[test]
fn block_headers_do_not_split_assignment_columns() {
    let source = "module m; always_comb begin
if (a && b) begin
x = a;
end
if (start && enabled) begin
long_name = b;
end
end endmodule";
    let out = layout(source, options());
    assert_eq!(out, layout(source, Options::default()));
    assert!(out.contains("x         = a;"), "{out}");
}

#[test]
fn nearby_chains_are_independent_across_regions_and_directives() {
    let source = "module m;
// > One
localparam int A = a | b;
// > Two
localparam int B = wide | c;
`ifdef MODE
assign a = k & v;
`else
assign b = long_name & v;
`endif
endmodule";
    assert_eq!(
        layout(source, options()),
        layout(source, Options::default())
    );
}

#[test]
fn long_chains_and_trailing_comments_are_stable() {
    let chain = vec!["item"; 400].join(" && ");
    let source = format!(
        "module m;\nassign a={chain};\nassign b=x && y; // first\nassign c=wide && z; // second\nendmodule"
    );
    let text = layout(&source, options());
    assert!(text.contains("b = x    && y;"), "{text}");
    let cols = columns(&text, "//");
    assert_eq!(cols[0], cols[1]);
}
