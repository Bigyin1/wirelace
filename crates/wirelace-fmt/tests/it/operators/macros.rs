//! Only operators outside macro calls contribute to the enclosing columns.

use super::{Options, columns, layout, options};

#[test]
fn define_bodies_are_preserved_and_nested_operators_are_local() {
    let definitions = r#"`define ACTIVE(x) ((x) && \
                   ready)
`define RX_VALID rx_valid
`define PICK(x,y) ((x) ? (y) : 0)
"#;
    let src = format!(
        "{definitions}module m;
assign a = `RX_VALID && ready && en;
assign b = `ACTIVE(a && b) && ok && run;

assign c = `PICK(`ACTIVE(x),  v) && rd;
assign d = `PICK(x,  data) && wr;
endmodule"
    );
    let out = layout(&src, options());
    assert!(out.starts_with(definitions), "{out}");
    assert!(out.contains("`ACTIVE(a && b)"), "{out}");
    assert!(out.contains("`PICK(`ACTIVE(x), v)"), "{out}");
    assert!(out.contains("`PICK(x, data)"), "{out}");
    let rows = columns(out.split_once("module m;").unwrap().1, "&&");
    assert_eq!(rows.len(), 4, "{out}");
    assert_eq!(rows[0].len(), 2);
    assert_eq!(rows[1].len(), 3);
    assert_eq!(rows[0], rows[1][1..], "{out}");
    assert_eq!(rows[2], rows[3], "{out}");
}

#[test]
fn if_and_case_keep_macro_conditions_and_values_separate() {
    let src = "module m; always_comb begin
if (`EN && rd) req = a | `DATA(v);
if (`VALID(w) && wr) req_long = `WRITE | b;
case (sel)
0: q = `MASK(a) & b;
1: q = longer_mask & b;
endcase
end endmodule";
    let out = layout(src, options());
    for op in ["&&", " | ", " & "] {
        let cols = columns(&out, op);
        assert_eq!(cols.len(), 2, "{out}");
        assert_eq!(cols[0], cols[1], "{out}");
    }
    assert!(out.contains("`MASK(a)"), "{out}");
}

#[test]
fn macro_offsets_widths_and_reductions_keep_their_own_columns() {
    for sign in ["+:", "-:"] {
        let src = format!(
            "`define LANE(n) ((n)*8)
`define BYTE_BITS 8
module m;
assign out[0 {sign} `BYTE_BITS]=data[`LANE(12) {sign} 8];
assign out[`LANE(1) {sign} `BYTE_BITS]=data[i {sign} 8];
assign x = |(`MASK(a) & b);
assign y = |(`OTHER_MASK(c) & d);
endmodule"
        );
        let out = layout(&src, options());
        let slices = columns(&out, sign);
        assert_eq!(slices[0].len(), 2, "{out}");
        assert_eq!(slices[0], slices[1], "{out}");
        let masks = columns(&out, " & ");
        assert_eq!(masks[0], masks[1], "{out}");
        assert_eq!(out.matches("`BYTE_BITS").count(), 2);
        assert!(out.contains("`LANE(12)"), "{out}");
    }
}

#[test]
fn assertions_and_named_parameters_accept_macro_operands() {
    let src = r#"module m;
initial begin
assert (`W == Width) else $error("a");
assert (OtherWidth == `BITS(x)) else $fatal();
end
fifo #(.DATA_OK(`DATA_W == W),.ADDR_OK(`ADDR_WIDTH == AW)) u(
.push_i(`VALID(a && b) && en),
.pop_i(`RX_VALID && ready)
);
endmodule"#;
    let out = layout(src, options());
    let eq = columns(&out, "==");
    assert_eq!(eq.len(), 4, "{out}");
    assert_eq!(eq[0], eq[1], "{out}");
    assert_eq!(eq[2], eq[3], "{out}");
    let arms = columns(&out, "else");
    assert_eq!(arms[0], arms[1], "{out}");
    let ops = columns(&out, "&&");
    assert_eq!(ops[0].len(), 2, "{out}");
    assert_eq!(ops[0][1..], ops[1], "{out}");
    assert!(out.contains("`VALID(a && b)"), "{out}");
}

#[test]
fn macro_connection_rows_are_boundaries_with_either_comma_style() {
    for row in [".`CONNECT(data_i)", "`PORT_PAIR"] {
        for leading in [false, true] {
            let sep = if leading { "\n," } else { ",\n" };
            let src = format!(
                "module m; fifo u(
.push_i(a && b){sep}{row}{sep}.pop_i(longer && d){sep}.en_i(`EN && v)
);endmodule"
            );
            let out = layout(&src, options());
            assert!(out.contains(row), "{out}");
            let ops = columns(&out, "&&");
            assert_eq!(ops.len(), 3, "{out}");
            assert!(out.contains("(a && b"), "{out}");
            assert_eq!(ops[1], ops[2], "{out}");
        }
    }
}

#[test]
fn conditional_branches_get_independent_columns() {
    let src = "module m;
assign a = l && v;
`ifdef ENABLE
assign b = `RX_VALID && d;
assign c = tx && e;
`else
assign d = tx_valid_now && k;
assign e = z && q;
`endif
assign f = c && y;
endmodule";
    let out = layout(src, options());
    let ops = columns(&out, "&&");
    assert_eq!(ops.len(), 6, "{out}");
    assert_eq!(ops[1], ops[2], "{out}");
    assert_eq!(ops[3], ops[4], "{out}");
    assert_ne!(ops[1], ops[3], "{out}");
    assert!(out.contains("a = l && v;"), "{out}");
    assert!(out.contains("f = c && y;"), "{out}");
}

#[test]
fn opaque_rows_do_not_supply_or_bridge_an_operator() {
    for row in [
        "`define DO_AND(x) ((x) && en)",
        "`DRIVE(s)",
        "assign mid = longer `OP b;",
        "assign mid = `VALID(data && en);",
        "assign mid = `VALID(data &&\n    en) && wr;",
        "(* wirelace_skip *) assign mid=`FOO(x)    && y;",
    ] {
        let src =
            format!("module m;\nassign a = x && y;\n{row}\nassign b = long_input && b;\nendmodule");
        let out = layout(&src, options());
        assert_eq!(out, layout(&src, Options::default()), "{row}");
    }
}

#[test]
fn object_defines_are_measured_as_written_in_each_context() {
    // The short name has the longer replacement, which itself contains &&.
    let src = r#"`define E (enable && link_ready)
`define RX_ENABLE 1'b1
`define WIDTH 8
`define W 32
`define OFFSET 16
`define BASE 0
module m;
localparam int A=`W == 32;
localparam int B=`WIDTH == 8;
typedef enum bit [3:0] {AA = `W ^ 1, BB = `WIDTH ^ 2} t;
logic a = `RX_ENABLE & enabled;
logic b = `E & en;
assign rx = `E && ready && valid;
assign tx = `RX_ENABLE && `E && ready;
assign bus[`BASE +: `WIDTH] = data[`OFFSET +: `WIDTH];
assign bus[`OFFSET +: `WIDTH] = data[`BASE +: `WIDTH];
initial begin
assert (`W >= 8) else $error("bad");
assert (`WIDTH >= 1) else $fatal();
end
always_comb begin
if (`E && `RX_ENABLE) a = `E | rx;
if (`RX_ENABLE && ready) b = `RX_ENABLE | tx;
end
fifo #(.DATA_OK(`W == 32),.ADDR_OK(`WIDTH == 8)) u(
.push_i(`E && en),
.pop_i(`RX_ENABLE && ready)
);
endmodule"#;
    let out = layout(src, options());
    let (definitions, body) = out.split_once("module m;").unwrap();
    assert_eq!(definitions, src.split_once("module m;").unwrap().0);
    for op in [
        " == ", " ^ ", " & ", " && ", " +: ", " >= ", " else ", " | ",
    ] {
        let rows = columns(body, op);
        assert!(!rows.is_empty(), "{op}\n{out}");
        assert_eq!(rows.len() % 2, 0, "{op}\n{out}");
        for pair in rows.as_chunks::<2>().0 {
            assert_eq!(pair[0], pair[1], "{op}\n{out}");
        }
    }
    assert!(
        body.contains("assign rx = `E         && ready && valid;"),
        "{out}"
    );
    assert!(
        body.contains("assign tx = `RX_ENABLE && `E    && ready;"),
        "{out}"
    );
    assert!(
        body.contains("bus[`BASE   +: `WIDTH] = data[`OFFSET +: `WIDTH]"),
        "{out}"
    );
    assert_eq!(body.matches("`WIDTH").count(), 8, "{out}");
}

#[test]
fn define_spelling_controls_the_padding_limit_even_after_redefinition() {
    let source = "`define A (p && q)
`define LONG_EN 1
module m;
assign a = `A && en;
assign b = `LONG_EN && valid;
`undef A
`define A 0
assign c = `A && en;
assign d = `LONG_EN && valid;
endmodule";
    for pad in [0, 5, 6] {
        let text = layout(
            source,
            Options {
                expression_max_pad: Some(pad),
                ..options()
            },
        );
        let rows = columns(text.split_once("module m;").unwrap().1, "&&");
        assert_eq!(rows.len(), 4, "{text}");
        assert_eq!(rows[0] == rows[1], pad == 6, "{text}");
        assert_eq!(rows[2] == rows[3], pad == 6, "{text}");
        assert_eq!(rows[0], rows[2], "{text}");
        assert!(text.contains("`undef A"), "{text}");
        assert!(text.contains("`define A 0"), "{text}");
    }
}

#[test]
fn positional_or_macro_supplied_ports_are_not_named_expressions() {
    for values in [
        "(`EN && valid),\n(long_enable && ready)",
        "`CONNECT(a && b),\n`CONNECT(long_enable && c)",
        ".`PORT(a && b),\n.`PORT(long_enable && c)",
    ] {
        let src = format!("module m; fifo u(\n{values}\n);endmodule");
        assert_eq!(
            layout(&src, options()),
            layout(&src, Options::default()),
            "{values}"
        );
    }
}
