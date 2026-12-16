// Standalone calls can supply a port or a group of ports.
`define AXI_PORTS(bus) .bus``_aw(bus.aw), .bus``_w(bus.w)
`define CLOCKS .clk(clk), .rst_n(rst_n)
`define DEBUG , .debug(debug)
`define STATUS(s) .s``_valid(s.valid), .s``_ready(s.ready),

(* wirelace_regions *)
module top;
  bridge u_main (
    // System
      `CLOCKS,
    // AXI
      // Inputs
        `AXI_PORTS(req),
        .enable_i(en),
      // Outputs
        .ready_o(ready),
        `AXI_PORTS(rsp),
    .irq_o(irq)
  );

  bridge u_leading (
    // > System
    `CLOCKS
    // > AXI
      // > Master
    ,`AXI_PORTS(m)
      // > Slave
    ,`AXI_PORTS(s)
`ifdef HAS_DEBUG
    // > Debug
    ,`AXI_PORTS(dbg)
`endif
    ,.irq_o(irq)
  );

  // The macro supplies its own separator on either side of the list.
  bridge u_hidden (
    // > Bus
    `STATUS(req)
    `STATUS(rsp)
    .clk(clk)
    // > Optional
    `DEBUG
  );

  // The first visible separator precedes a macro, with no named rows.
  bridge u_macros (
    // System
       `CLOCKS
    // AXI
      ,`AXI_PORTS(bus)
  );
endmodule
