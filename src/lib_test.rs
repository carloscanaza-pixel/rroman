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
    let tests = [
        ("I", 1),
        ("II", 2),
        ("III", 3),
        ("IV", 4),
        ("V", 5),
        ("VI", 6),
        ("IX", 9),
        ("X", 10),
        ("XIV", 14),
        ("XV", 15),
        ("XIX", 19),
        ("XX", 20),
        ("XXXIX", 39),
        ("XL", 40),
        ("XLIV", 44),
        ("XLIX", 49),
        ("L", 50),
        ("XC", 90),
        ("XCIX", 99),
        ("C", 100),
        ("CCC", 300),
        ("CD", 400),
        ("D", 500),
        ("CM", 900),
        ("M", 1000),
        ("MCMLXXXIV", 1984),
        ("MM", 2000),
        ("MMMCMXCIX", 3999),
    ];

    for &(input, expected) in &tests {
        assert_eq!(from_roman(input), Ok(expected));
    }
}

#[test]
fn test_from_roman_invalid() {
    let invalid_inputs = [
        ("empty string", ""),
        ("invalid characters", "XVIA"),
        ("lowercase input", "xiv"),
        ("mixed case input", "Xiv"),
        ("spaces inside", "X I V"),
        ("spaces padding", " XIV "),
        ("illegal repetition I", "IIII"),
        ("illegal repetition X", "XXXX"),
        ("illegal repetition C", "CCCC"),
        ("illegal repetition M", "MMMM"),
        ("illegal repetition V", "VV"),
        ("illegal repetition L", "LL"),
        ("illegal repetition D", "DD"),
        ("subtractive I cannot precede L", "IL"),
        ("subtractive I cannot precede C", "IC"),
        ("subtractive I cannot precede D", "ID"),
        ("subtractive I cannot precede M", "IM"),
        ("subtractive X cannot precede D", "XD"),
        ("subtractive X cannot precede M", "XM"),
        ("subtractive V cannot precede X", "VX"),
        ("subtractive L cannot precede C", "LC"),
        ("subtractive D cannot precede M", "DM"),
        ("out of order additive", "IVI"),
        ("out of order prefix", "IXV"),
        ("prefix repeated", "IIV"),
    ];

    for &(name, input) in &invalid_inputs {
        assert_eq!(
            from_roman(input),
            Err("invalid Roman numeral"),
            "[{}] Expected error for '{}'",
            name,
            input
        );
    }
}

#[test]
fn test_round_trip() {
    for i in 1..=3999 {
        let roman_str = to_roman(i).unwrap();
        let back_int = from_roman(&roman_str).unwrap();
        assert_eq!(back_int, i);
    }
}
