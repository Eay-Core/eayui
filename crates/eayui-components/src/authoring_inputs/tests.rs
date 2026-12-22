use super::*;

const USD: usize = 0;
const IDR: usize = 1;
const EUR: usize = 2;
const PHONE_ID: usize = 0;
const PHONE_US: usize = 1;
const PHONE_SG: usize = 2;

#[test]
fn currency_groups_thousands_per_locale() {
    assert_eq!(format_currency_amount("1234567.891", USD), "1,234,567.89");
    assert_eq!(format_currency_amount("1234567", IDR), "1.234.567");
    assert_eq!(format_currency_amount("1000.50", IDR), "1.000");
    assert_eq!(format_currency_amount("1234.5", EUR), "1.234,5");
    assert_eq!(format_currency_amount("0007", USD), "7");
    assert_eq!(format_currency_amount("abc", USD), "");
}

#[test]
fn currency_ignores_extra_decimal_points() {
    assert_eq!(format_currency_amount("1.2.3", USD), "1.23");
}

#[test]
fn phone_formats_per_country() {
    assert_eq!(
        format_phone_digits("4155550192", PHONE_US),
        "(415) 555-0192"
    );
    assert_eq!(format_phone_digits("91234567", PHONE_SG), "9123 4567");
    assert_eq!(
        format_phone_digits("81234567890", PHONE_ID),
        "812-3456-7890"
    );
    assert_eq!(
        format_phone_digits("41555501929999", PHONE_US),
        "(415) 555-0192"
    );
    assert_eq!(format_phone_digits("", PHONE_US), "");
}

#[test]
fn phone_validation_counts_digits_only() {
    assert!(is_valid_phone("(415) 555-0192", PHONE_US));
    assert!(!is_valid_phone("41555501921", PHONE_US));
    assert!(!is_valid_phone("123", PHONE_ID));
    assert!(is_valid_phone("812-3456-789", PHONE_ID));
}

#[test]
fn password_strength_ladder() {
    assert_eq!(analyze_password("").strength, PasswordStrength::Empty);
    assert_eq!(analyze_password("Ab1!").strength, PasswordStrength::Weak);
    assert_eq!(
        analyze_password("abcdefgh").strength,
        PasswordStrength::Weak
    );
    assert_eq!(
        analyze_password("abcdefg1").strength,
        PasswordStrength::Fair
    );
    assert_eq!(
        analyze_password("Abcdefg1!").strength,
        PasswordStrength::Good
    );
    assert_eq!(
        analyze_password("Abcdefghijk1!").strength,
        PasswordStrength::Strong
    );
    let a = analyze_password("Abcdefg1!");
    assert!(a.has_len_8 && a.has_upper && a.has_digit && a.has_symbol);
}

#[test]
fn generated_password_uses_csprng_and_shuffles_classes() {
    let mut seen = std::collections::HashSet::new();
    let mut first_classes = std::collections::HashSet::new();
    for _ in 0..32 {
        let pw = generate_strong_password();
        assert_eq!(pw.chars().count(), 16);
        assert_eq!(analyze_password(&pw).strength, PasswordStrength::Strong);
        assert!(
            seen.insert(pw.clone()),
            "CSPRNG collision on 16-char password"
        );
        let first = pw.chars().next().unwrap();
        let cls = if first.is_ascii_uppercase() {
            0
        } else if first.is_ascii_lowercase() {
            1
        } else if first.is_ascii_digit() {
            2
        } else {
            3
        };
        first_classes.insert(cls);
    }
    // Shuffling places different character classes at position 0.
    assert!(first_classes.len() >= 2);

    // Configurable generator respects length and character class flags.
    let custom = generate_password(&PasswordGeneratorConfig::new().length(24).symbols(false));
    assert_eq!(custom.chars().count(), 24);
    assert!(custom.chars().all(|c| c.is_ascii_alphanumeric()));

    // Test-only deterministic helper stays reproducible for snapshot tests.
    assert_eq!(
        generate_strong_password_for_tests(42),
        generate_strong_password_for_tests(42)
    );
    assert_ne!(
        generate_strong_password_for_tests(1),
        generate_strong_password_for_tests(2)
    );
}

#[test]
fn mention_query_tracks_last_token() {
    assert_eq!(
        active_mention_query("hi @bo"),
        Some((MentionKind::User, "bo"))
    );
    assert_eq!(
        active_mention_query("see #dev"),
        Some((MentionKind::Channel, "dev"))
    );
    assert_eq!(
        active_mention_query("line\n@"),
        Some((MentionKind::User, ""))
    );
    assert_eq!(active_mention_query("hi @bo "), None);
    assert_eq!(active_mention_query("email a@b"), None);
}

#[test]
fn extract_mentions_strips_punctuation() {
    assert_eq!(
        extract_mentions("ping @ana, and #dev. ok"),
        ["@ana", "#dev"]
    );
    assert!(extract_mentions("lone @, and # here").is_empty());
}
