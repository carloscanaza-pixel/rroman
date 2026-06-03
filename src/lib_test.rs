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
