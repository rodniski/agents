// O Burn registra os tipos da GPU com `linkme`, em seções soltas do binário. No Windows com o
// toolchain GNU, o ligador descarta essas seções e a GPU falha com "Expected type ... to implement".
fn main() {
    let var = |v| std::env::var(v).unwrap_or_default();
    if var("CARGO_CFG_TARGET_OS") == "windows" && var("CARGO_CFG_TARGET_ENV") == "gnu" {
        println!("cargo:rustc-link-arg=-Wl,--no-gc-sections");
    }
}
