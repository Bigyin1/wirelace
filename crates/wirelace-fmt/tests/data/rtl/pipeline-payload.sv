// A register bank transports several fields through one packed payload.
module transport;
stage #(.W(WIDTH),.Reset(1'b1)) u_stage(
.clk(clk),.rst_n(reset_n),
.din({tag_d,rd_idx_d,byte_mask_d,data_d}),
.dout({tag_q,rd_idx_q,byte_mask_q,data_q})
);
always_comb begin
unique case(mode)
MIN,SLT: compare=negative;
MAX,GE: compare=!negative;
default: compare=zero;
endcase
end
endmodule
