use super::*;

#[test]
fn test_to_roman() {
    assert_eq!(to_roman(1), Ok("I".to_string()));
}
