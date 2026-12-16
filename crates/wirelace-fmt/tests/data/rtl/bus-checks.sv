// Macro bodies and optional reset checks must stay on their original branch.
`define CHECK_W(x,y) assert ($bits(x)==(y)) else $error("width");
module checks;
initial begin
`CHECK_W(req.addr,ADDR_W)
`ifdef HAS_DATA
`CHECK_W(req.data,DATA_W)
`else
assert (!req.write) else $fatal(1,"unexpected write");
`endif
end
assign ex_match=(ex_rd == rs) && ex_en && (rs != '0);
assign wb_match=(wb_rd == rs) && wb_en && (rs != '0);
endmodule
