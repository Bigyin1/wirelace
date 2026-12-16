// An inferred region may mix local constants, types and their signals.
(* wirelace_regions *)
module controller;
  // State
    localparam int Width=2;
    typedef enum logic [Width-1:0] {
      IDLE=0,
      ACTIVE=1
    } state_t;
    state_t state_q;
  logic outside;
endmodule

// A type can also open a nested group.
interface bus_if;
  // Protocol
    // Commands
      typedef enum logic {READ,WRITE} command_t;
      localparam command_t ResetCmd=READ;
    // Payload
      typedef struct packed {command_t cmd; logic valid;} req_t;
  req_t request;
endinterface

// Explicit groups keep constants and types together, ending before signals.
module decoder;
  // > Encoding
localparam int Width=2;
    // > Operations
typedef enum logic [Width-1:0] {ADD,SUB} op_t;
localparam op_t ResetOp=ADD;
op_t op_q;
endmodule

package types_pkg;
  // > Status
typedef enum logic {OK,ERROR} status_t;
localparam status_t DefaultStatus=OK;

typedef logic valid_t;
endpackage
