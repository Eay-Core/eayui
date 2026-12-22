//! Form and authoring power-up components:
//! - [`RichTextEditor`] — block-based WYSIWYG editor with formatting toolbar and slash menu
//! - [`PasswordInput`] — visibility toggle, live strength/entropy meter, rule checklist & generator
//! - [`PhoneInput`] — international country selector, formatted mask, and E.164 validation
//! - [`CurrencyInput`] — multi-currency formatted input with quick amount chips
//! - [`MentionInput`] — `@user` and `#channel` composer with live GPU autocomplete popup
//! - [`EmojiPicker`] — categorized searchable reaction & symbol picker with tone swatches

mod currency_input;
mod emoji_picker;
mod mention_input;
mod password_gen;
mod password_input;
mod phone_input;
mod rich_text_editor;

pub use currency_input::{
    CURRENCIES, CurrencyInput, CurrencyInputStyle, CurrencySpec, ResolvedCurrencyInputStyle,
    format_currency_amount, resolve_currency_input_style,
};
pub use emoji_picker::{
    EMOJI_CATALOG, EmojiCategory, EmojiItem, EmojiPicker, EmojiPickerStyle, EmojiTone,
    ResolvedEmojiPickerStyle, filter_emoji_catalog, resolve_emoji_picker_style,
};
pub use mention_input::{
    MentionCandidate, MentionInput, MentionInputStyle, MentionKind, ResolvedMentionInputStyle,
    active_mention_query, extract_mentions, resolve_mention_input_style,
};
pub use password_gen::{
    PasswordGeneratorConfig, generate_password, generate_strong_password,
    generate_strong_password_for_tests,
};
pub use password_input::{
    PasswordAnalysis, PasswordInput, PasswordInputStyle, PasswordStrength,
    ResolvedPasswordInputStyle, analyze_password, resolve_password_input_style,
};
pub use phone_input::{
    PHONE_COUNTRIES, PhoneCountry, PhoneInput, PhoneInputStyle, ResolvedPhoneInputStyle,
    format_phone_digits, is_valid_phone, resolve_phone_input_style,
};
pub use rich_text_editor::{
    ResolvedRichTextEditorStyle, RichBlock, RichBlockKind, RichTextEditor, RichTextEditorStyle,
    resolve_rich_text_editor_style,
};

#[cfg(test)]
mod tests;
