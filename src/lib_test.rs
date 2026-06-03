use super::*;

#[test]
fn test_to_roman() {
    assert_eq!(to_roman(1), Ok("I".to_string()));
    assert_eq!(to_roman(2), Ok("II".to_string()));
    assert_eq!(to_roman(3), Ok("III".to_string()));
    assert_eq!(to_roman(4), Ok("IV".to_string()));
    assert_eq!(to_roman(5), Ok("V".to_string()));
}
