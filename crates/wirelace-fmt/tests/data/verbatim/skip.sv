// An item carrying `(* wirelace_skip *)` is written as it was read, moved as
// a block to where it stands. It ends the table it would be in.
module m;
  logic a;
  (* wirelace_skip *)
  logic   [7:0]    hand_aligned;
  logic [3:0] b;

      (* wirelace_skip *) assign x = { a,  b,
                                        c,  d };
  assign yy=a;
  assign z=b;

  always_comb begin
    (* wirelace_skip *)
    if (a)   q = 1;  else   q = 0;
    r=1;
  end
endmodule

(* wirelace_skip *)
module   kept ( input a,
                input b );
endmodule

// Among other attributes too.
(* keep, wirelace_skip *)
module   also_kept;
endmodule

// A comment asks for nothing, nor does another attribute.
// wirelace-fmt: skip
(* wirelace_skipped *)
module   formatted;
endmodule
