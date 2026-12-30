fn main() {
  let config = slint_build::CompilerConfiguration::new()
    .with_style("native".into())
    .with_bundled_translations("lang");
  slint_build::compile_with_config("ui/mainWindow.slint", config).unwrap();
}
