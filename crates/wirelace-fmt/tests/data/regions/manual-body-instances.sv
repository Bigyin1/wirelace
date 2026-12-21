// wirelace: regions
// An instance can start two nested groups. Each separator closes one.
module pipeline;
    // ----- Pipeline
        // --- Capture
            sampler u_sampler (

            );
            always_ff @(posedge clk_i) begin
                data_q<=data_i;
            end
            assign captured_o=data_q;
        // ----
        always_ff @(posedge clk_i) begin
            valid_q<=valid_i;
        end
        assign valid_o=valid_q;
    // --
    assign ready_o=!valid_q;
endmodule

// Connections have their own groups inside a parameterized instance.
module top;
  // Channel
    logic valid;
    channel #(.Width(8)) u_channel (
      // Handshake
        .valid_o(valid),
        .ready_i(ready),
      .data_i(data)
    );
    assign busy_o=valid;
  monitor u_monitor (.active_i(valid));
endmodule
