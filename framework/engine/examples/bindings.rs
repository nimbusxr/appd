//! Print the engine's interface as TypeScript. `mise run bindings` writes it to the host.
fn main() {
    print!("{}", appd_engine::bindings::typescript());
}
