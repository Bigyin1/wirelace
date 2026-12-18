use wirelace_fmt::*;
use wirelace_parse::SyntaxTree;

mod controls;

fn formatted(source: &str, options: Options) -> String {
    let run = |text| {
        let tree = SyntaxTree::parse("options.sv", text);
        assert!(tree.diagnostics().is_empty(), "{:?}", tree.diagnostics());
        format(&tree, &options).unwrap()
    };
    let once = run(source.to_owned());
    assert_eq!(run(once.clone()), once, "changed on the second pass");
    once
}

#[test]
fn parameter_and_pattern_commas_are_independent() {
    let source = "module d #(parameter int W=1,parameter int SIZE=123,parameter int DEPTH=3)();
localparam t S='{
a:1,
longer:555,
default:0
};
endmodule";
    let options = Options {
        align_parameter_commas: true,
        pattern_layout: ListLayout::Vertical,
        pattern_alignment: PatternAlignment::Colon,
        ..Options::default()
    };
    let text = formatted(source, options);
    assert!(text.contains("parameter int W     = 1   ,\n  parameter int SIZE  = 123 ,"));
    assert!(text.contains("a      : 1,\n      longer : 555,\n      default: 0\n"));
    let text = formatted(
        source,
        Options {
            align_parameter_commas: false,
            align_pattern_commas: true,
            ..options
        },
    );
    assert!(text.contains("parameter int W     = 1,"));
    assert!(text.contains("a      : 1   ,\n      longer : 555 ,\n      default: 0\n"));
}

#[test]
fn expression_limit_does_not_change_parameter_names_or_equals() {
    let source = "module d #(parameter int W=1,parameter int SIZE=123,parameter int DEPTH=3)();
assign z = a |
long_condition_value |
z;
endmodule";
    let options = Options {
        align_parameter_commas: true,
        expression_max_pad: Some(0),
        ..Options::default()
    };
    let off = formatted(source, options);
    let on = formatted(
        source,
        Options {
            expression_max_pad: Some(32),
            ..options
        },
    );
    assert!(off.contains("W     = 1,"));
    assert!(on.contains("W     = 1   ,"));
    assert!(off.contains("a |\n"));
    assert!(on.contains("a                    |\n"));
    assert_eq!(
        off,
        formatted(
            source,
            Options {
                expression_max_pad: None,
                max_pad: 12,
                align_parameter_commas: false,
                ..options
            }
        )
    );
}

#[test]
fn pattern_layout_can_keep_packed_rows_without_padding_internal_commas() {
    let options = Options {
        pattern_layout: ListLayout::Preserve,
        pattern_alignment: PatternAlignment::None,
        align_pattern_commas: true,
        ..Options::default()
    };
    let text = formatted(
        "module m; localparam t S = '{\na:1,b:2,\nlonger:555,\ndefault:0\n}; endmodule",
        options,
    );
    assert!(
        text.contains("a: 1, b: 2  ,\n      longer: 555 ,"),
        "{text}"
    );
    assert!(
        formatted("module m; localparam t S = '{a:1,b:2}; endmodule", options)
            .contains("'{a: 1, b: 2}")
    );
}

#[test]
fn leading_commas_align_concat_values_under_the_first_name() {
    let source = "module m; assign some = {irq_1\n , irq_2\n ,irq_3}; endmodule";
    for concat_layout in [ListLayout::Compact, ListLayout::Preserve] {
        let options = Options {
            concat_layout,
            ..Options::default()
        };
        let text = formatted(source, options);
        assert!(
            text.contains(
                "  assign some = { irq_1\n                , irq_2\n                , irq_3};"
            ),
            "{text}"
        );
    }
}

#[test]
fn vertical_concat_reserves_the_comma_width_even_with_comments() {
    let options = Options {
        concat_layout: ListLayout::Vertical,
        indent: 4,
        ..Options::default()
    };
    let text = formatted(
        "module m; assign some = {\n// Interrupts\nirq_1, irq_2\n, // Optional\nirq_3}; endmodule",
        options,
    );
    assert!(text.contains("              // Interrupts\n              irq_1\n            , irq_2\n            , // Optional\n              irq_3\n    };"), "{text}");
    assert!(text.lines().all(|line| line.trim_end() == line));
}

#[test]
fn deeply_nested_leading_commas_fit_the_formatter_stack() {
    let source = format!(
        "module m; assign v = {}b{}; endmodule",
        "{a\n,".repeat(250),
        "}".repeat(250)
    );
    formatted(&source, Options::default());
}

#[test]
fn leading_commas_are_local_to_each_concat() {
    let source = "module m; assign v = {2{a,b\n,c,d}}; assign w = {a,b}; endmodule";
    let text = formatted(source, Options::default());
    assert!(
        text.contains("{2{ a, b\n               , c, d}};"),
        "{text}"
    );
    assert!(text.contains("assign w = {a, b};"));
}

#[test]
fn concat_groups_keep_breaks_and_crlf_inside_replication() {
    let options = Options {
        concat_layout: ListLayout::Preserve,
        ..Options::default()
    };
    let text = formatted(
        "module m;\r\nassign y={2{a,b,\r\nc,d}};\r\nendmodule",
        options,
    );
    assert!(text.contains("{2{a, b,\r\n"), "{text}");
    assert!(text.contains("c, d}};"));
    assert!(!text.replace("\r\n", "").contains('\n'));
}

#[test]
fn nested_vertical_list_cannot_be_flattened_by_a_call() {
    let options = Options {
        concat_layout: ListLayout::Vertical,
        ..Options::default()
    };
    let text = formatted(
        "module m; assign y=f({a,b,\nc},1); assign x={p,q}; endmodule",
        options,
    );
    assert!(text.contains("{\n"), "{text}");
    assert!(text.contains("a,\n") && text.contains("b,\n") && text.contains("c\n"));
    assert!(text.contains("{p, q}"));
}

#[test]
fn adjacent_ternaries_share_columns_and_align_the_wrapped_alternative() {
    let source = "module m;
assign compl = aa ? other :
               (some3 | some4);
assign some  = a  ? b : c;
assign some2 = a  ? bb : c;
endmodule";
    let options = Options {
        inline_ternary_alignment: TernaryAlignment::Both,
        ..Options::default()
    };
    assert_eq!(
        formatted(source, options),
        "module m;
  assign compl = aa ? other :
                      (some3 | some4);
  assign some  = a  ? b     : c;
  assign some2 = a  ? bb    : c;
endmodule\n"
    );
    let question = formatted(
        source,
        Options {
            inline_ternary_alignment: TernaryAlignment::Question,
            ..options
        },
    );
    assert!(question.contains("aa ? other :\n                 (some3 | some4);"));
    assert!(question.contains("some  = a  ? b : c;"));
    let plain = formatted(
        source,
        Options {
            inline_ternary_alignment: TernaryAlignment::None,
            ..Options::default()
        },
    );
    assert!(plain.contains("some  = a ? b : c;"));
    assert_eq!(
        formatted(
            source,
            Options {
                expression_max_pad: Some(0),
                ..options
            }
        ),
        plain
    );
}

#[test]
fn a_wrapped_alternative_moves_with_both_assignment_and_question_padding() {
    let source = "module m; always_comb begin
x = a ? b :
    c;
longer = match_i ? wide : d;
end endmodule";
    let text = formatted(
        source,
        Options {
            inline_ternary_alignment: TernaryAlignment::Both,
            ..Options::default()
        },
    );
    assert!(
        text.contains(
            "    x      = a       ? b    :
                       c;
    longer = match_i ? wide : d;"
        ),
        "{text}"
    );
}

#[test]
fn ternary_columns_stop_at_unrelated_rows_and_respect_the_margin() {
    let source = "module m;
assign q = a ? b : long_word;
assign value = a ? another : d;

assign q = en ? a :
           very_long_alternative;
assign r = x ? v : z;
assign t = signal;
assign s = longer_sel ? data : x;
// A new group
assign u = a ? b : c;
endmodule";
    let text = formatted(
        source,
        Options {
            width: 36,
            inline_ternary_alignment: TernaryAlignment::Both,
            ..Options::default()
        },
    );
    assert!(text.contains("assign q     = a ? b : long_word;"), "{text}");
    assert!(text.contains("en ? a :\n             very_long_alternative;"));
    assert!(text.contains("r = x  ? v : z;"));
    assert!(text.contains("u = a ? b : c;"));
    assert!(text.lines().all(|line| line.len() <= 36), "{text}");
}

#[test]
fn both_ternary_columns_and_the_final_alternative() {
    let source = "module m; assign out= a ? 1 :\nenable ? value :\n0; endmodule";
    let options = Options {
        ternary_alignment: TernaryAlignment::Both,
        ..Options::default()
    };
    let text = formatted(source, options);
    assert!(
        text.contains(
            "a      ? 1     :\n               enable ? value :\n                        0;"
        ),
        "{text}"
    );
    let question = formatted(
        source,
        Options {
            ternary_alignment: TernaryAlignment::Question,
            ..options
        },
    );
    assert!(question.contains("a      ? 1 :\n"));
    let off = formatted(
        source,
        Options {
            max_pad: 0,
            ..options
        },
    );
    assert!(off.contains("a ? 1 :\n"));
    let flat = formatted("module m; assign x=a?b:enable?d:e; endmodule", options);
    assert!(flat.contains("a ? b : enable ? d : e"));
}

#[test]
fn case_columns_stop_at_comments_and_blocks() {
    let source = "module d; always_comb begin
priority casex (sel)
0: a = 1;
2'b1?: value = 2;
// another
default: x = 33;
endcase
end endmodule";
    let text = formatted(
        source,
        Options {
            case_alignment: CaseAlignment::Body,
            ..Options::default()
        },
    );
    assert!(text.contains("0:     a     = 1;\n      2'b1?: value = 2;"));
    assert!(text.contains("default: x = 33;"));
    let text = formatted(
        "module m; always_comb unique casez (s) 1: a=0; 10,20: long_name = 6; default: begin a=1; end endcase endmodule",
        Options {
            case_alignment: CaseAlignment::Colon,
            ..Options::default()
        },
    );
    assert!(
        text.contains("1     : a         = 0;\n    10, 20: long_name = 6;"),
        "{text}"
    );
    assert!(text.contains("default: begin"));
}

#[test]
fn case_body_and_assignment_columns_align_independently() {
    let source = "module m; always_comb begin
case (sel)
0: a = b;
10: x |= v;
default: d >>>= 2;
endcase
end endmodule";
    let text = formatted(
        source,
        Options {
            case_alignment: CaseAlignment::Body,
            ..Options::default()
        },
    );
    assert!(
        text.contains(
            "0:       a    = b;
      10:      x   |= v;
      default: d >>>= 2;"
        ),
        "{text}"
    );
}

#[test]
fn single_statement_layout_keeps_blocks_and_line_comments() {
    let source = "module m; always_comb begin
if (x) a += 1; else if (load) abc = 2; else z <= 0;
for(int i=0;i<4;i++) q[i]=i;
if (cond) begin y=42; end
end endmodule";
    let text = formatted(
        source,
        Options {
            single_statement: SingleStatement::Expand,
            ..Options::default()
        },
    );
    assert!(text.contains("if (x)\n      a  += 1;"));
    assert!(text.contains("else\n      z  <= 0;"));
    assert!(text.contains("i++)\n      q[i] = i;"));
    assert!(text.contains("if (cond) begin"));
    let options = Options {
        single_statement: SingleStatement::Compact,
        ..Options::default()
    };
    assert!(formatted(&text, options).contains("i++) q[i] = i;"));
    let text = formatted(
        "module m; always_comb begin if (a) // keep\nx=1; else\nx=0; end endmodule",
        options,
    );
    assert!(text.contains("// keep\n      x = 1;"), "{text}");
    assert!(text.contains("else x = 0;"));
}

#[test]
fn ordinary_comments_are_optional_and_explicit_headings_always_work() {
    let source = "module m;\n// Storage\n  logic q;\n// > A\nlogic x;\nendmodule";
    let text = formatted(
        source,
        Options {
            infer_regions: InferRegions::Always,
            ..Options::default()
        },
    );
    assert!(text.contains("// Storage\n    logic q"));
    let text = formatted(
        &format!("(* wirelace_regions *) {source}"),
        Options {
            infer_regions: InferRegions::Never,
            ..Options::default()
        },
    );
    assert!(text.contains("// Storage\n  logic q;"));
    assert!(text.contains("// > A\n    logic x;"));
}

#[test]
fn forced_leading_reserves_a_space_even_after_a_pinned_separator() {
    let source = "module m; child u(.clk(clk), // clock
// signals
.d(data),.q(outp)); endmodule";
    let text = formatted(
        source,
        Options {
            instance_commas: InstanceCommas::Leading,
            infer_regions: InferRegions::Always,
            ..Options::default()
        },
    );
    assert!(text.contains("// signals\n     .d"), "{text}");
    assert!(text.contains("\n    ,.q"));
}

#[test]
fn inferred_axi_macro_and_named_channels_share_a_column() {
    let source = "module m; bridge u(
    // axi4 R
        `AXI4_R_ICN_MACRO(,perif_,)
    // axi4 AW
        ,.awid_i (awid)
        ,.awvalid_i(valid)
); endmodule";
    let text = formatted(
        source,
        Options {
            infer_regions: InferRegions::Always,
            ..Options::default()
        },
    );
    assert!(text.contains(
        "    // axi4 R\n       `AXI4_R_ICN_MACRO(, perif_, )\n    // axi4 AW\n      ,.awid_i"
    ));
    assert!(text.contains("\n      ,.awvalid_i"));
}

#[test]
fn moving_a_leading_comma_keeps_the_blank_that_ends_a_region() {
    let source = "module m; bridge u(
    // > Clock
    .clk(clk)

    ,`AXI_PORTS(bus)
); endmodule";
    let text = formatted(
        source,
        Options {
            instance_commas: InstanceCommas::Trailing,
            ..Options::default()
        },
    );
    assert!(text.contains("      .clk (clk),\n\n    `AXI_PORTS(bus)"));
}

#[test]
fn macro_connections_follow_comma_and_region_settings() {
    let source = "module m; child u(
 // AXI
   `AW(a,b),
   `W,
   .ready_i(ready),
 .done(done)
); endmodule";
    let options = Options {
        infer_regions: InferRegions::Always,
        instance_commas: InstanceCommas::Leading,
        ..Options::default()
    };
    let leading = formatted(source, options);
    assert!(leading.contains("// AXI\n       `AW(a, b)\n      ,`W\n      ,.ready_i"));
    assert!(leading.contains("\n    ,.done"));
    let trailing = formatted(
        &leading,
        Options {
            instance_commas: InstanceCommas::Trailing,
            ..options
        },
    );
    assert!(trailing.contains("// AXI\n      `AW(a, b),\n      `W,\n      .ready_i"));
    assert!(trailing.contains("\n    .done"));
    assert!(formatted(source, Options::default()).contains("// AXI\n    `AW"));
}

#[test]
fn macros_inside_expressions_are_not_connection_rows() {
    let source = "module m;
child u(`WIDTH, data);
child v(
 // > Expressions
 `BUS
   .valid,
 `INDEX[0],
 `BASE + 1
);
assign q = f(`A, `B);
endmodule";
    let text = formatted(source, Options::default());
    assert!(text.contains("child u (`WIDTH, data);"));
    assert!(text.contains("// > Expressions\n    `BUS.valid,\n    `INDEX[0],\n    `BASE + 1"));
    assert!(text.contains("f(`A, `B)"));
}

#[test]
fn sibling_connection_groups_can_have_local_columns() {
    let source = "module m; child u(
 // > Clock
 .clk(clk),
 .rst_n(rst_n),
 // > AXI
   // > AW
   .aw_id_o(aw_id),
   // > W
   .w(w)
); endmodule";
    let text = formatted(
        source,
        Options {
            region_alignment: RegionAlignment::Local,
            ..Options::default()
        },
    );
    assert!(text.contains("// > W\n        .w (w)"));
    assert!(text.contains(".clk   (clk  )"));
    assert!(formatted(source, Options::default()).contains(".w       (w    )"));
}

#[test]
fn trailing_instance_commas_and_parenthesis_policies() {
    let source = "module m; child #(.X(1)\n,.LONG(12)) u(.a(data)\n,.empty()\n,.b(x)); endmodule";
    let options = Options {
        instance_commas: InstanceCommas::Trailing,
        pad_empty_connections: false,
        ..Options::default()
    };
    let text = formatted(source, options);
    assert!(text.contains(".X    (1 ),"));
    assert!(text.contains(".empty (),"));
    assert!(text.contains(".b     (x   )"));
    let text = formatted(
        source,
        Options {
            instance_alignment: InstanceAlignment::Open,
            ..options
        },
    );
    assert!(text.contains(".b     (x)"));
    let text = formatted(
        source,
        Options {
            instance_alignment: InstanceAlignment::None,
            ..options
        },
    );
    assert!(text.contains(".b (x)"));
}

#[test]
fn turning_off_terminator_padding_keeps_name_alignment() {
    let options = Options {
        align_port_commas: false,
        align_semicolons: false,
        ..Options::default()
    };
    let text = formatted(
        "module m(input logic clk,output logic [3:0] data); logic q; logic longer; endmodule",
        options,
    );
    assert!(text.contains("logic       clk,"));
    assert!(text.contains("logic q;\n  logic longer;"));
}

#[test]
fn nested_syntax_accepts_non_default_layouts() {
    let options = Options {
        single_statement: SingleStatement::Compact,
        case_alignment: CaseAlignment::Body,
        pattern_layout: ListLayout::Vertical,
        concat_layout: ListLayout::Preserve,
        ternary_alignment: TernaryAlignment::Both,
        ..Options::default()
    };
    for (name, source) in crate::generate::deep_nestings(300) {
        let tree = SyntaxTree::parse("deep.sv", source);
        let once = format(&tree, &options).unwrap();
        let twice = format(&SyntaxTree::parse("deep.sv", once.clone()), &options).unwrap();
        assert_eq!(twice, once, "{name}");
    }
}

#[test]
fn directives_macros_and_skipped_tables_retain_their_tokens() {
    let source = "module m;
(* wirelace_skip *)
assign x = {  a,    b };
child u(
  .a(a)
`ifdef EXTRA
  ,.foo(`VALUE(2))
`endif
  ,.clk(clk)
);
endmodule";
    for instance_commas in [InstanceCommas::Leading, InstanceCommas::Trailing] {
        let text = formatted(
            source,
            Options {
                instance_commas,
                concat_layout: ListLayout::Vertical,
                ..Options::default()
            },
        );
        assert!(text.contains("assign x = {  a,    b };"));
        assert!(text.contains("`ifdef EXTRA\n    ,.foo"));
        assert!(text.contains("`VALUE(2)"));
        assert!(text.contains("`endif\n    ,.clk"));
    }
}

#[test]
fn narrow_ternary_drops_padding_before_it_exceeds_the_margin() {
    let text = formatted(
        "module m; assign o= x ? a_long_value :\nlong_signal ? b :\n0; endmodule",
        Options {
            width: 32,
            expression_max_pad: Some(64),
            ternary_alignment: TernaryAlignment::Both,
            ..Options::default()
        },
    );
    assert!(text.lines().all(|line| line.len() <= 32), "{text}");
    assert!(text.contains("x ? a_long_value :\n"));
}

#[test]
fn empty_last_connection_does_not_reserve_an_invisible_prefix() {
    let source = "module m; child #(.A(a),.B(b),) u(.d(d),.q(q),); endmodule";
    for instance_commas in [
        InstanceCommas::Leading,
        InstanceCommas::Trailing,
        InstanceCommas::Auto,
    ] {
        let out = formatted(
            source,
            Options {
                instance_commas,
                ..Options::default()
            },
        );
        assert!(
            out.lines().all(|l| !l.is_empty() && l.trim_end() == l),
            "{out}"
        );
        assert_eq!(out.matches(',').count(), 4, "{out}");
    }
}

#[test]
fn positional_macros_stay_positional_when_width_forces_a_break() {
    let source = "module m; child #(`DATA_WIDTH, `ADDRESS_BITS) u(.clk(clk), .q(data)); endmodule";
    let options = Options {
        width: 38,
        instance_commas: InstanceCommas::Leading,
        ..Options::default()
    };
    let out = formatted(source, options);
    assert!(out.contains("`DATA_WIDTH,\n"), "{out}");
    assert!(out.contains(",.q"), "{out}");
    let macros = "module m; child u(\n`AW\n,`W\n); endmodule";
    let trailing = formatted(
        macros,
        Options {
            instance_commas: InstanceCommas::Trailing,
            ..options
        },
    );
    assert!(trailing.contains("`AW,\n"), "{trailing}");
    let region = formatted(
        "module m; child u(\n// > AXI\n`AW,\n`W\n); endmodule",
        options,
    );
    assert!(
        region.contains("// > AXI\n       `AW\n      ,`W"),
        "{region}"
    );
}

#[test]
fn preserved_concatenations_do_not_reflow_the_enclosing_call_or_cast() {
    let cases = [
        r#"module m; initial begin encoded = $sformatf("%8h", {rs3, funct2(), rs2, rs1, funct3(), rd, opcode()}); end endmodule"#,
        r#"module m; always_comb begin for(int e=0;e<4;e++) data[16*e +: 16]={{8{src[8*e+7]}},src[8*e +: 8]}; end endmodule"#,
        r#"module m; child u(.alert_rx_i((2*$bits(alert_pkg::alert_rx_t))'({2{alert_pkg::ALERT_RX_DEFAULT}})),.alert_tx_o()); endmodule"#,
        r#"module m; initial log_event("received", {"payload=", driver.get_full_name(), " id=", tr.convert2string()}); endmodule"#,
    ];
    for source in cases {
        for width in (38..=100).step_by(2) {
            let options = Options {
                width,
                concat_layout: ListLayout::Preserve,
                ..Options::default()
            };
            formatted(source, options);
        }
    }
}

#[test]
fn nested_leading_commas_are_local_to_parameters_ports_and_concatenations() {
    let source = r#"module m;
bridge #(.AW(8)
,.DW(32)) u(.clk(clk)
  // > AW
    ,`AW_BUS(a)
    ,.addr(a)
  // > W
    ,`W_BUS(b)
    ,.data({irq_1
    ,irq_2
    ,{2{irq_3
    ,irq_4}}})

,.done()
);
endmodule"#;
    for instance_commas in [
        InstanceCommas::Auto,
        InstanceCommas::Leading,
        InstanceCommas::Trailing,
    ] {
        for concat_layout in [
            ListLayout::Compact,
            ListLayout::Preserve,
            ListLayout::Vertical,
        ] {
            let out = formatted(
                source,
                Options {
                    instance_commas,
                    concat_layout,
                    ..Options::default()
                },
            );
            let col = |token: &str| out.lines().find_map(|line| line.find(token)).unwrap();
            assert_eq!(col("irq_1"), col("irq_2"), "{out}");
            assert_eq!(col("irq_3"), col("irq_4"), "{out}");
            assert!(out.contains(", irq_2") && out.contains(", irq_4"), "{out}");
            assert_eq!(col(".AW"), col(".DW"), "{out}");
            assert_eq!(col(".clk"), col(".done"), "{out}");
            assert!(out.contains("// > AW\n      ,`AW_BUS(a)"), "{out}");
            if instance_commas == InstanceCommas::Trailing {
                assert!(!out.contains(",.DW") && !out.contains(",.done"), "{out}");
            } else {
                assert!(out.contains(",.DW") && out.contains(",.done"), "{out}");
                assert_eq!(col("`AW_BUS"), col(".addr"), "{out}");
            }
        }
    }
}

#[test]
fn a_standalone_comma_does_not_choose_auto_style_or_move_out_of_an_ifdef() {
    let source = "module m; child u(.clk(clk)
,
.foo(foo)
,.q(q)
`ifdef HAS_BUS
,.bus(bus)
`endif
,.done(ready)
); endmodule";
    for instance_commas in [
        InstanceCommas::Auto,
        InstanceCommas::Leading,
        InstanceCommas::Trailing,
    ] {
        let out = formatted(
            source,
            Options {
                instance_commas,
                ..Options::default()
            },
        );
        assert!(out.contains("\n    ,\n"), "{out}");
        assert!(out.contains("`ifdef HAS_BUS\n    ,.bus"), "{out}");
        assert!(out.contains("`endif\n    ,.done"), "{out}");
        assert_eq!(
            out.contains(",.q"),
            instance_commas != InstanceCommas::Trailing,
            "{out}"
        );
    }
}
