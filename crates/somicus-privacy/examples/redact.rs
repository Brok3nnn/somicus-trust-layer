//! Redacts a short text with the Privacy Shield's rules and prints it before and after, then rehydrates an answer that
//! uses two of the tokens. No name model and no network: the rules find the name here because a cue word
//! ("Customer:") comes before it.
//!
//! ```text
//! cargo run -p somicus-privacy --example redact
//! ```
//!
//! The data is synthetic: a reserved example domain, a telephone number from a range reserved for use in drama, and
//! an IBAN commonly used as an example in documentation.

use std::io::Write as _;

use somicus_privacy::PrivacyShield;
use somicus_uigraph::ClassifiedText;

/// What the screen shows.
const SCREEN_TEXT: &str = "\
Customer: Jane Smith asked for a refund of invoice 2291.
E-mail jane.smith@example.com, phone +44 20 7946 0958.
Refund account: IBAN GB82 WEST 1234 5698 7654 32.";

/// An answer as a model could write it after reading the redacted text: it knows the tokens, not the values.
const MODEL_ANSWER: &str =
    "Send the refund confirmation to ⟦EMAIL_1⟧ and address ⟦PERSON_1⟧ by name.";

fn main() -> std::io::Result<()> {
    let mut shield = PrivacyShield::new();
    let redacted = shield.redact_text(&ClassifiedText::content_value(SCREEN_TEXT));

    let mut out = std::io::stdout().lock();
    writeln!(out, "Before redaction:")?;
    write_indented(&mut out, SCREEN_TEXT)?;
    writeln!(out, "\nAfter redaction:")?;
    write_indented(&mut out, redacted.as_inner())?;
    writeln!(
        out,
        "\nValues kept in the in-memory token vault: {}",
        shield.vault().len()
    )?;
    writeln!(
        out,
        "\nAn answer that uses the tokens, as a model would send it:"
    )?;
    write_indented(&mut out, MODEL_ANSWER)?;
    writeln!(out, "\nThe same answer, rehydrated on the device:")?;
    write_indented(&mut out, &shield.rehydrate(MODEL_ANSWER))
}

/// Writes each line of `text` indented by two spaces.
fn write_indented(out: &mut impl std::io::Write, text: &str) -> std::io::Result<()> {
    for line in text.lines() {
        writeln!(out, "  {line}")?;
    }
    Ok(())
}
