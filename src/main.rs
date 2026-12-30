use std::error::Error;

#[cfg(not(test))]
use sys_locale::get_locale;

#[cfg(not(test))]
slint::include_modules!();

#[cfg(not(test))]
fn main() -> Result<(), Box<dyn Error>> {
  let lang_code = get_lang_code(get_locale())?;

  slint::select_bundled_translation(&lang_code)
    .unwrap_or_else(|_| eprintln!("Translation for '{}' not found", lang_code));

  let ui = MainWindow::new()?;

  ui.on_exit(|| {
    std::process::exit(0);
  });

  ui.run()?;

  Ok(())
}

fn get_lang_code(locale: Option<String>) -> Result<String, Box<dyn Error>> {
  let locale = locale.unwrap_or_else(|| String::from("en"));

  let lang_code = locale
    .split(['-', '_'])
    .next()
    .filter(|code| !code.is_empty())
    .unwrap_or("en");

  Ok(lang_code.to_owned())
}

#[cfg(test)]
mod tests {
  use super::get_lang_code;

  #[test]
  fn returns_english_for_missing_locale() {
    assert_eq!(get_lang_code(None).unwrap(), "en");
  }

  #[test]
  fn returns_english_for_empty_locale() {
    assert_eq!(get_lang_code(Some(String::new())).unwrap(), "en");
  }

  #[test]
  fn extracts_language_code_from_hyphenated_locale() {
    assert_eq!(get_lang_code(Some(String::from("de-DE"))).unwrap(), "de");
  }

  #[test]
  fn extracts_language_code_from_underscored_locale() {
    assert_eq!(get_lang_code(Some(String::from("pt_BR"))).unwrap(), "pt");
  }

  #[test]
  fn returns_english_for_locale_starting_with_separator() {
    assert_eq!(get_lang_code(Some(String::from("-de"))).unwrap(), "en");
  }
}
