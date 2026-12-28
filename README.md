# grpc-calculator

## Features

- gRPC server with proto compilation via `build.rs`
- `Add` and `Divide` RPCs (uses `tonic::Status` for error handling, e.g. divide by zero)
- Client binary talking to the server
- Server reflection
- Shared state (`Arc<RwLock<u64>>`) tracking request count
- `Admin` service with an auth interceptor (`Bearer some-secret-token`)
- gRPC-Web + permissive CORS via `tonic-web` and `tower-http`

## Project layout

- `proto/calculator.proto` — service and message definitions
- `build.rs` — compiles the proto and emits the descriptor set for reflection
- `src/main.rs` — server (`server` binary)
- `src/client.rs` — client (`client` binary)

## Running

Requires the `protoc` compiler.

```bash
# terminal 1
cargo run --bin server

# terminal 2
cargo run --bin client
```
