//! Column boundaries in real RTL shapes. Check every example twice.
use wirelace_fmt::{Options, TernaryAlignment, format};
use wirelace_parse::SyntaxTree;

fn layout(source: &str, options: Options) -> String {
    let run = |s| format(&SyntaxTree::parse("test.sv", s), &options).unwrap();
    let first = run(source.to_owned());
    assert_eq!(first, run(first.clone()), "unstable output for {source}");
    first
}

fn columns(text: &str, token: char) -> Vec<usize> {
    text.lines().filter_map(|s| s.find(token)).collect()
}

const BUS: &str = r"interface mem;
typedef struct packed {
 // > Command
   // > Decode
     // > Details
 logic valid;
 logic [7:0] opcode;
   // > Payload
 logic [15:0] data;
 logic ready;
} req_t;
modport host(
 // > Command
   // > Address
 input ack,
 output addr,
   // > Data
 input data_ready,
 output data,
 // > Clock
 input clk
);
endinterface";

#[test]
fn nested_fields_and_modports_use_local_end_columns() {
    let out = layout(BUS, Options::default());
    assert!(
        out.contains("        // > Details\n          logic       valid  ;"),
        "{out}"
    );
    assert!(
        out.contains("        input  ack  ,\n        output addr ,"),
        "{out}"
    );
    assert!(out.contains("        input  data_ready ,\n        output data       ,"));
    let plain = layout(
        BUS,
        Options {
            align_modport_commas: false,
            align_struct_members: false,
            ..Options::default()
        },
    );
    assert!(
        plain.contains("        // > Details\n          logic"),
        "{plain}"
    );
    assert!(plain.contains("        input  ack,\n        output addr,"));
    assert!(plain.contains("opcode;"));
}

#[test]
fn inferred_members_and_short_lists() {
    let out = layout(
        r"(* wirelace_regions *)
interface link;
typedef union packed {
 // Header
   logic [7:0] raw;
   logic [1:0][3:0] nibbles;
} views_t;
modport tx(input clk,output valid,input ready);
endinterface",
        Options::default(),
    );
    assert!(out.contains("    // Header\n      logic"), "{out}");
    assert!(
        out.contains("modport tx (input clk, output valid, input ready);"),
        "{out}"
    );
}

#[test]
fn compare_decimal_indices_on_both_sides_and_in_named_connections() {
    let source = r"module channel;
assign y[7:0]=x[31:24];
assign y[31:24]=x[7:0];
assign a[1][9]=b[9];
assign a[20][10]=b[10];
mux u(.i(a[1]),.long_i(a[22]),.o(),.r(very_long_signal_name));
endmodule";
    let out = layout(source, Options::default());
    for part in ["y[ 7: 0]", "x[ 7: 0]", "a[ 1][ 9]", "b[ 9]", "(a[ 1]"] {
        assert!(out.contains(part), "{out}");
    }
    for options in [
        Options {
            align_indices: false,
            ..Options::default()
        },
        Options {
            expression_max_pad: Some(0),
            ..Options::default()
        },
    ] {
        assert!(!layout(source, options).contains("[ "));
    }
}

#[test]
fn a_new_array_shape_macro_or_blank_line_ends_an_index_run() {
    for middle in [
        "b[12]",
        "a[12:10]",
        "a[1][12]",
        "a[Width]",
        "a[1+:8]",
        "a[4'd2]",
        "a[`LANE]",
        "`SELECT(a, 2)",
    ] {
        let out = layout(
            &format!("module m; assign x=a[1]; assign y={middle}; assign z=a[10]; endmodule"),
            Options::default(),
        );
        assert!(out.contains("a[1]"), "{out}");
    }
    let out = layout(
        "module m; assign x=a[1];\n\nassign y=a[10]; endmodule",
        Options::default(),
    );
    assert!(out.contains("a[1]"));
}

#[test]
fn close_limit_is_independent_of_opening_and_empty_connections() {
    let src = "module m; fifo i(.a(x),.data(payload),.open(),.ctl(control_bus_valid)); endmodule";
    let out = layout(src, Options::default());
    let ends: Vec<_> = out
        .lines()
        .filter(|s| s.trim_start().starts_with('.'))
        .filter_map(|s| s.find(')'))
        .collect();
    assert_eq!(ends, vec![ends[0]; 4], "{out}");
    let limited = layout(
        src,
        Options {
            instance_close_max_pad: Some(2),
            ..Options::default()
        },
    );
    assert_eq!(columns(&limited, '('), columns(&out, '('));
    assert!(limited.contains("(x)"), "{limited}");
    assert!(limited.contains("(payload)"), "{limited}");
    let tight = layout(
        src,
        Options {
            instance_close_max_pad: Some(0),
            pad_empty_connections: false,
            ..Options::default()
        },
    );
    assert!(tight.contains("()"), "{tight}");
}

#[test]
fn inline_ternaries_in_case_arms_and_connections() {
    for source in [
        "module m; always_comb case(sel) 0:q=x?word:y; 1:q=valid?d:z; endcase endmodule",
        "module m; fifo u(.data(x?word:y), .next(valid?d:z)); endmodule",
        "module m; assign a=x?word:y; assign b=valid?d:z; endmodule",
    ] {
        let out = layout(source, Options::default());
        for token in ['?', ':'] {
            let at: Vec<_> = out.lines().filter_map(|l| l.rfind(token)).collect();
            assert_eq!(at.len(), 2, "{out}");
            assert_eq!(at[0], at[1], "{out}");
        }
        let plain = layout(
            source,
            Options {
                inline_ternary_alignment: TernaryAlignment::None,
                ..Options::default()
            },
        );
        let at = columns(&plain, '?');
        assert_ne!(at[0], at[1], "{plain}");
        let _ = layout(
            source,
            Options {
                width: 24,
                ..Options::default()
            },
        );
    }
}
