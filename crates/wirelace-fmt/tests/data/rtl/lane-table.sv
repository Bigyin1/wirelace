// Format descriptors and lane permutations. The manual map stays intact.
package precision;
typedef struct packed {logic [4:0] exponent;logic [5:0] fraction;} encoding_t;
localparam encoding_t Formats[3]='{
'{5,10}, // narrow
'{8,23}, // standard
'{11,52} // wide
};
function automatic logic [31:0] shuffle(input logic [31:0] word);
logic [7:0] lane[4];
(* wirelace_skip *) begin
  lane[3] = word[31:24]; lane[2] = word[15: 8];
  lane[1] = word[23:16]; lane[0] = word[ 7: 0];
end
return {lane[3],lane[2],lane[1],lane[0]};
endfunction
endpackage
