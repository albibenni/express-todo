fn main() {
    slint_build::compile_with_config(
        "ui/main.slint",
        slint_build::CompilerConfiguration::new()
            .with_style("fluent-dark".into())
            .with_debug_info(std::env::var("PROFILE").as_deref() != Ok("release")),
    )
    .expect("could not compile the Express Todo dialog");
}
