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
        (40, "XL"),
        (50, "L"),
        (90, "XC"),
        (100, "C"),
        (400, "CD"),
        (500, "D"),
        (900, "CM"),
        (1000, "M"),
    ];

    for &(input, expected) in &tests {
        assert_eq!(to_roman(input), Ok(expected.to_string()));
    }
}
