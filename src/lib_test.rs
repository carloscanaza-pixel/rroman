use super::*;

#[test]
fn test_to_roman() {
    let tests = [
        (1, "I"),
        (2, "II"),
        (3, "III"),
        (4, "IV"),
        (5, "V"),
        (6, "VI"),
        (9, "IX"),
        (10, "X"),
        (14, "XIV"),
        (15, "XV"),
        (19, "XIX"),
        (20, "XX"),
        (39, "XXXIX"),
        (40, "XL"),
        (44, "XLIV"),
        (49, "XLIX"),
        (50, "L"),
        (90, "XC"),
        (99, "XCIX"),
        (100, "C"),
        (300, "CCC"),
        (400, "CD"),
        (500, "D"),
        (900, "CM"),
        (1000, "M"),
        (1984, "MCMLXXXIV"),
        (2000, "MM"),
        (3999, "MMMCMXCIX"),
    ];

    for &(input, expected) in &tests {
        assert_eq!(to_roman(input), Ok(expected.to_string()));
    }
}

#[test]
fn test_to_roman_out_of_bounds() {
    let invalid_inputs = [-100, -1, 0, 4000, 5000, 10000];

    for &input in &invalid_inputs {
        assert_eq!(
            to_roman(input),
            Err("number out of bounds: must be between 1 and 3999")
        );
    }
}

#[test]
fn test_from_roman() {
    assert_eq!(from_roman("I"), Ok(1));
    assert_eq!(from_roman("II"), Ok(2));
    assert_eq!(from_roman("III"), Ok(3));
}
