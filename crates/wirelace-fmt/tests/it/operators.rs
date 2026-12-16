//! Optional operator alignment only relates adjacent, compatible rows.
use wirelace_fmt::{CaseAlignment, Options, format};
use wirelace_parse::SyntaxTree;

mod macros;
mod rtl;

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

#[test]
fn same_wrapper_only() {
    for wrapper in ["", "|", "&", "~|", "~&", "^", "~^", "^~", "!", "~"] {
        let src =
            format!("module m;assign x={wrapper}(a & b);assign y={wrapper}(wide & d);endmodule");
        let text = layout(&src, options());
        assert!(text.contains("(a    & b)"), "{text}");
    }
    for other in [
        "(wide & d)",
        "wide & d",
        "&(wide & d)",
        "|((wide & d))",
        "|(wide & d & e)",
        "f(wide & d)",
    ] {
        let src = format!("module m;assign x=|(a & b);assign y={other};endmodule");
        assert_eq!(
            layout(&src, options()),
            layout(&src, Options::default()),
            "{other}"
        );
    }
}

#[test]
fn immediate_assertions_align_condition_and_else() {
    let source = r#"module m;initial begin
assert (a == longer) else $fatal(1, "first");
assert (width == b) else $error("second");
assert (other_width != c) else $error("third");
end endmodule"#;
    let text = layout(source, options());
    let cond = columns(&text, "==");
    let arms = columns(&text, "else");
    assert_eq!(cond[0], cond[1], "{text}");
    assert_eq!(arms[0], arms[1], "{text}");
    assert!(text.contains("assert (other_width != c) else"), "{text}");
    assert_ne!(text, layout(source, Options::default()));
}

#[test]
fn unrelated_assertions_do_not_join_or_bridge_a_group() {
    for gap in [
        "assert (wider == b);",
        "assert property (wider == b) else $error();",
        "assume (wider == b) else $error();",
        "assert (wider == b) else begin $error(); end",
        "assert (wider ==\n b) else $error();",
        "assert #0 (wider == b) else $error();",
    ] {
        let src = format!(
            "module m;initial begin assert (a == b) else $error(); {gap} assert (other == c) else $fatal(); end endmodule"
        );
        assert_eq!(
            layout(&src, options()),
            layout(&src, Options::default()),
            "{gap}"
        );
    }
}

#[test]
fn both_sides_of_slices_align_independently() {
    for sign in ["+:", "-:"] {
        let source = format!(
            "module m;always_comb begin
out[9*4 {sign} 4]=lut[data[9*4 {sign} 4]];
out[10*4 {sign} 4]=lut[data[10*4 {sign} 4]];
end
assign a=mem[x][i {sign} 8];
assign b=mem[y][offset {sign} 8];endmodule"
        );
        let text = layout(&source, options());
        let positions = columns(&text, sign);
        assert_eq!(positions[0].len(), 2, "{text}");
        assert_eq!(positions[0], positions[1], "{text}");
        assert_eq!(positions[2], positions[3], "{text}");
        assert_ne!(text, layout(&source, Options::default()));
    }
}

#[test]
fn slices_require_the_same_path_direction_and_side() {
    for next in [
        "data[offset -: 8]",
        "lut[data[offset +: 8]]",
        "data[k][offset +: 8]",
        "data[offset +: 8][k]",
        "data[offset:0]",
        "f(data[offset +: 8])",
        "{data[offset +: 8], b}",
        "data[offset +: 8] | mask",
    ] {
        let source = format!("module m;assign a=data[i +: 8];assign b={next};endmodule");
        assert_eq!(
            layout(&source, options()),
            layout(&source, Options::default()),
            "{next}"
        );
    }
    let source = "module m;assign a=data[i +: 8];assign out[long_offset +: 8]=data;endmodule";
    assert_eq!(
        layout(source, options()),
        layout(source, Options::default())
    );
}

#[test]
fn inline_loops_do_not_share_columns_with_their_headers() {
    let src = "module m;always_comb case (size)
0: for (int k=0;k<8;k++) out[k*8 +: 8]=data[offset*8 +: 8];
1: for (int k=0;k<4;k++) out[k*16 +: 16]=data[offset*8 +: 16];
default: out=data;
endcase endmodule";
    let out = layout(src, options());
    assert_eq!(
        out,
        layout(
            src,
            Options {
                align_operators: false,
                ..options()
            }
        )
    );
    assert_eq!(out.matches("int k").count(), 2, "{out}");
}

#[test]
fn named_connections_keep_commas_comments_and_closing_parens() {
    let src = "module m; fifo #(.A(x && y),.B(wide && z)) u(
.clk_i
// > data
,.push_i(a && b)
,.pop_i(longer && d)
,.unused()
,.foo
,.*
);endmodule";
    let text = layout(src, options());
    let ops = columns(&text, "&&");
    assert_eq!(ops.len(), 4, "{text}");
    assert_eq!(ops[0], ops[1], "{text}");
    assert_eq!(ops[2], ops[3], "{text}");
    assert!(text.contains(",.push_i"), "{text}");
    let closing = columns(&text, ")");
    assert_eq!(closing[3], closing[4], "{text}");
    assert_eq!(closing[4], closing[5], "{text}");
}

#[test]
fn empty_implicit_and_complex_connections_interrupt_alignment() {
    for gap in [
        ".unused(),",
        ".name,",
        "// > region",
        "`ifdef ENABLE\n.other(a && b),\n`endif",
        ".x(fun(wider && d)),",
        ".x(wide &&\n d),",
    ] {
        let src =
            format!("module m;fifo u(.push_i(a && b),\n{gap}\n.pop_i(long_signal && d));endmodule");
        let text = layout(&src, options());
        assert!(text.contains("(a && b"), "{gap}\n{text}");
    }
    let src = "module m;initial call(.a(x && y), .b(very_long && z));endmodule";
    assert_eq!(layout(src, options()), layout(src, Options::default()));
}

#[test]
fn narrow_rows_and_disabled_padding_preserve_existing_layout() {
    let src = r#"module m;
initial begin
assert (a == long_value) else $error("mismatch");
assert (width == b) else $error("wrong");
end
assign a = data[i +: LongWidth];
assign b = data[offset +: 8];
fifo u(.push_i(a && long_value),.pop_i(long_input && y));
endmodule"#;
    for width in 24..75 {
        let base = Options {
            width,
            ..Options::default()
        };
        let natural = layout(src, base);
        assert_eq!(
            natural,
            layout(
                src,
                Options {
                    align_operators: true,
                    expression_max_pad: Some(0),
                    ..base
                }
            )
        );
        let output = layout(src, Options { width, ..options() });
        let max = natural.lines().map(str::len).max().unwrap().max(width);
        assert!(
            output.lines().all(|l| l.len() <= max),
            "width={width}\n{output}"
        );
    }
}
