fn main() {
    slint_build::compile_with_config(
        "ui/main.slint",
        slint_build::CompilerConfiguration::new()
            .with_style("fluent-dark".into())
            // ElementQuery needs this UI metadata in every profile, including
            // release tests. It is separate from Rust's debug symbols.
            .with_debug_info(true),
    )
    .expect("could not compile the Express Todo dialog");
}
