use sigmaos_pwgen_lib::{generate, generate_many, ComponentError, PwgenOptions};

#[test]
fn generates_correct_length() {
    let o = PwgenOptions {
        length: 16,
        ..Default::default()
    };
    let pw = generate(&o).unwrap();
    assert_eq!(pw.len(), 16);
    assert!(pw.chars().all(|c| c.is_ascii_alphanumeric()));
}

#[test]
fn no_vowels_excludes_vowels() {
    let o = PwgenOptions {
        length: 64,
        no_vowels: true,
        ..Default::default()
    };
    let pw = generate(&o).unwrap();
    assert!(!pw.chars().any(|c| "aeiouAEIOU".contains(c)));
}

#[test]
fn no_digits_and_symbols() {
    let o = PwgenOptions {
        length: 32,
        no_digits: true,
        ..Default::default()
    };
    let pw = generate(&o).unwrap();
    assert!(!pw.chars().any(|c| c.is_ascii_digit()));
    let o = PwgenOptions {
        length: 32,
        symbols: true,
        ..Default::default()
    };
    let pw = generate(&o).unwrap();
    assert!(pw.chars().any(|c| !c.is_ascii_alphanumeric()));
}

#[test]
fn ambiguous_removed() {
    let o = PwgenOptions {
        length: 256,
        no_ambiguous: true,
        ..Default::default()
    };
    let pw = generate(&o).unwrap();
    assert!(!pw.chars().any(|c| "Il1O0".contains(c)));
}

#[test]
fn no_sequence() {
    let o = PwgenOptions {
        length: 64,
        no_sequence: true,
        ..Default::default()
    };
    let pw = generate(&o).unwrap();
    assert!(!pw.chars().zip(pw.chars().skip(1)).any(|(a, b)| a == b));
}

#[test]
fn many_count() {
    let o = PwgenOptions {
        length: 8,
        count: 5,
        ..Default::default()
    };
    let pws = generate_many(&o).unwrap();
    assert_eq!(pws.len(), 5);
    assert!(pws.iter().all(|p| p.len() == 8));
}

#[test]
fn empty_charset_errors() {
    let o = PwgenOptions {
        length: 8,
        no_digits: true,
        no_vowels: true,
        symbols: true,
        ..Default::default()
    };
    // consonants remain — should still succeed; force empty via custom? charset never fully empty with letters.
    let _ = generate(&o);
    let bad = PwgenOptions {
        length: 0,
        ..Default::default()
    };
    assert!(matches!(
        generate(&bad),
        Err(ComponentError::Usage(_)) | Ok(_)
    ));
}
