// wirelace: regions
// A generate region and the items inside it can have separate headings.
module lanes;
    // Datapath
        // Replication
            generate
                // Input
                    // Registers
                        for (genvar i=0; i<N; i++) begin : g_lane
                            reg_slice u_reg (.d(in_i[i]),.q(out_o[i]));
                        end
                assign busy_o=|out_o;
            endgenerate
            assign ready_o=!busy_o;
        // ----
        assign active_o=enable_i;
    // --
    assign idle_o=!active_o;
endmodule

// Generate constructs can also appear directly in a module.
module route;
    // Routing
        // Lanes
            for (genvar k=0;k<N;k++) begin : g_route
                // Lane signals
                    logic bit_q;
                    assign bit_q=data_i[k];
                assign data_o[k]=bit_q;
            end
        // Control
            if (Bypass) begin : g_bypass
                assign valid_o=valid_i;
            end else begin : g_pipe
                pipeline u_valid (.d(valid_i),.q(valid_o));
            end
        // Mode
            case (Mode)
                0: assign select_o=0;
                default: assign select_o=1;
            endcase
    assign ready_o=ready_i;
endmodule

// Procedural statements are not generate items.
module control;
  always_comb begin
    // State
        // Select
            if (load_i) begin
                next_o=data_i;
            end else begin
                next_o=hold_i;
            end
  end
endmodule

// A conditional in a generated scope cannot end either enclosing group.
module banks;
  // Storage
    // Banks
      generate
        if (HasBank) begin : gen
          // Flags
            `ifdef A
              logic a;
            `else
              logic b;
            `endif
        end
      endgenerate
  assign done=1;
endmodule

// A level directive stays at the margin even after an indented generate.
module ungrouped;
  // Channel
    generate
      assign valid_o=valid_i;
    endgenerate
    // Control
    `ifdef ENABLE
    assign ctrl_o=ctrl_i;
    `endif
endmodule
