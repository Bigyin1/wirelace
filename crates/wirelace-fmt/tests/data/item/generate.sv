// Explicit generate regions format the same items as implicit ones.
module regs;
generate
    // One register per lane.
    for (genvar i=0;i<N;i++) begin : gen_reg
        always_ff @(posedge clk) begin
            if      (clear) begin
                q[i]<=0;
            end else if      (en[i]) begin
                q[i]<=d[i];
            end
        end
    end
    if      (BYPASS) begin : gen_bypass
        assign out=d;
    end else begin : gen_output
        assign out=q;
    end
endgenerate
endmodule
