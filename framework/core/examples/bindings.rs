//! Print the core's interface as TypeScript. `mise run bindings` writes it to the host.
fn main() {
    print!("{}", appd_core::bindings::typescript());
}
