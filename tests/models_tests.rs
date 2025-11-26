use rust_coding_test::models::format_decimal;
use rust_decimal_macros::dec;

#[test]
fn test_format_decimal_rounding() {
    let d1 = dec!(1.234567);
    let formatted = format_decimal(d1);
    assert_eq!(formatted, "1.2346");

    let d2 = dec!(1.234512);
    let formatted = format_decimal(d2);
    assert_eq!(formatted, "1.2345");
}

#[test]
fn test_format_decimal_integer() {
    let d = dec!(1);
    let formatted = format_decimal(d);
    assert_eq!(formatted, "1.0000");
}

#[test]
fn test_format_decimal_exact_precision() {
    let d = dec!(1.2345);
    let formatted = format_decimal(d);
    assert_eq!(formatted, "1.2345");
}

#[test]
fn test_format_decimal_negative() {
    let d = dec!(-10.5);
    let formatted = format_decimal(d);
    assert_eq!(formatted, "-10.5000");
}

#[test]
fn test_format_decimal_zero() {
    let d = dec!(0);
    let formatted = format_decimal(d);
    assert_eq!(formatted, "0.0000");
}

#[test]
fn test_format_decimal_four_decimal_places() {
    let d = dec!(4.0001);
    let formatted = format_decimal(d);
    assert_eq!(formatted, "4.0001");
}
