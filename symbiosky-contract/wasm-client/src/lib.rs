use wasm_client_anchor::create_program_client;
use wasm_client_anchor::create_program_client_macro;

// 1. Generate the main client struct, pointing to your program's ID
create_program_client!(symbiosky_contract::ID, MyProgramClient);

// 2. Create a macro that will generate request builders
create_program_client_macro!(symbiosky_contract, MyProgramClient);

// 3. For each instruction in your program, generate a request builder.
//    - Use "optional:args" if the instruction struct has no fields.
//    - Omit it if the instruction struct has fields.
// my_program_client_request_builder!(InitializeConfig);
