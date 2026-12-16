//! RTL field extraction and simple address arithmetic.
use super::{Options, columns, layout, options};

#[test]
fn dotted_targets_values_and_connections_keep_separate_dimensions() {
    let source = "module m;
assign out_p.data[7:0] = req . header.words[10][31:24];
assign out_p.data[15:8] = req.header.words[9][7:0];
child u(.low_i(bus.data[7:0]),.high_i(bus.data[31:24]));
endmodule";
    for instance_commas in [
        wirelace_fmt::InstanceCommas::Leading,
        wirelace_fmt::InstanceCommas::Trailing,
    ] {
        let out = layout(
            source,
            Options {
                instance_commas,
                ..Options::default()
            },
        );
        for part in [
            "out_p.data[ 7:0] = req.header.words[10][31:24]",
            "out_p.data[15:8] = req.header.words[ 9][ 7: 0]",
            "(bus.data[ 7: 0])",
            "(bus.data[31:24])",
        ] {
            assert!(out.contains(part), "{out}");
        }
    }
}

#[test]
fn declaration_initializers_do_not_require_operator_alignment() {
    let src = "module m;
wire [6:0] opcode=instr[6:0];
logic [4:0] funct5=instr[31:27];
logic [2:0] f=instr[7:5];
localparam int Byte=cfg.word[7:0];
localparam int LastByte=cfg.word[31:24];
endmodule";
    let out = layout(src, Options::default());
    assert!(out.contains("opcode = instr[ 6: 0]"), "{out}");
    assert!(out.contains("f      = instr[ 7: 5]"), "{out}");
    assert!(out.contains("Byte     = cfg.word[ 7: 0]"), "{out}");
    for opts in [
        Options {
            align_indices: false,
            ..options()
        },
        Options {
            expression_max_pad: Some(0),
            ..options()
        },
    ] {
        let out = layout(src, opts);
        assert!(out.contains("f = instr[7:5]"), "{out}");
        assert!(out.contains("cfg.word[7:0]"), "{out}");
    }
}

#[test]
fn initializer_padding_is_local_to_a_complete_reference() {
    for (a, b) in [
        ("req.data[1]", "rsp.data[10]"),
        ("req.data[1]", "req.mask[10]"),
        ("req.data[1]", "req.data[10:9]"),
        ("req.data[1]", "req.data[10][0]"),
        ("req.data[1]", "req.data[10 +: 1]"),
        ("req.data[1]", "req.data[8'd10]"),
        ("req.data[1]", "req.data[`LANE]"),
        ("req.data[1]", "req.data[off+10]"),
        ("req[0].data[1]", "req[0].data[10]"),
        ("`REQ.data[1]", "`REQ.data[10]"),
        ("get().data[1]", "get().data[10]"),
    ] {
        let src = format!("module m;logic x={a};logic other={b};endmodule");
        let out = layout(&src, options());
        assert!(out.contains(&format!("x = {a};")), "{out}");
    }
}

#[test]
fn arithmetic_matches_one_exact_operator_per_row() {
    for op in ["+", "-", "*", "<<", ">>"] {
        let src = format!(
            "module m;
localparam int A=Base {op} 4;
localparam int B=EndBase {op} 8;
assign a=cfg.x {op} 4;
assign b=cfg.addr {op} 8;
always_comb begin
x=a {op} 1'b1;
y=longer {op} 1'b1;
end endmodule"
        );
        let out = layout(&src, options());
        let positions = columns(&out, op);
        assert_eq!(positions.len(), 6, "{out}");
        for pair in positions.as_chunks::<2>().0 {
            assert_eq!(pair[0], pair[1], "{out}");
        }
        for opts in [
            Options::default(),
            Options {
                expression_max_pad: Some(2),
                ..options()
            },
        ] {
            let out = layout(&src, opts);
            assert!(out.contains(&format!("= Base {op} 4;")), "{out}");
            assert!(out.contains(&format!("= cfg.x {op} 4;")), "{out}");
        }
    }
}

#[test]
fn arithmetic_excludes_nested_expressions_and_mixed_operators() {
    for (a, b) in [
        ("x + 1", "longer - 1"),
        ("x * 1", "longer / 1"),
        ("x / 1", "longer / 1"),
        ("x + 1", "longer + 1 + 2"),
        ("x + 1", "longer + `INC"),
        ("x + 1", "`BASE + 1"),
        ("x + 1", "func(y) + 1"),
        ("x + 1", "longer[2] + 1"),
        ("x + 1", "int'(longer) + 1"),
        ("x + 1", "longer + (n * 2)"),
        ("x + 1", "longer + \"value\""),
    ] {
        let src = format!("module m;assign a={a};assign b={b};endmodule");
        assert_eq!(
            layout(&src, options()),
            layout(&src, Options::default()),
            "{src}"
        );
    }
    let src = "module m;child u(.a(x+1),.b(longer+1));endmodule";
    assert_eq!(layout(src, options()), layout(src, Options::default()));
}
