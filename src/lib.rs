#[cfg(test)]
#[path = "lib_test.rs"]
mod tests;

use regex::Regex;
use std::sync::OnceLock;

static ROMAN_REGEX: OnceLock<Regex> = OnceLock::new();

fn is_valid_roman(roman: &str) -> bool {
    let re = ROMAN_REGEX.get_or_init(|| {
        Regex::new(r"^M{0,3}(CM|CD|D?C{0,3})(XC|XL|L?X{0,3})(IX|IV|V?I{0,3})$").unwrap()
    });
    re.is_match(roman)
}

pub fn to_roman(mut num: i32) -> Result<String, &'static str> {
    if num < 1 || num > 3999 {
        return Err("number out of bounds: must be between 1 and 3999");
    }

    let mappings = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut result = String::new();
    for &(value, symbol) in &mappings {
        while num >= value {
            result.push_str(symbol);
            num -= value;
        }
    }
    Ok(result)
}

pub fn from_roman(roman: &str) -> Result<i32, &'static str> {
    if roman.is_empty() || !is_valid_roman(roman) {
        return Err("invalid Roman numeral");
    }
    let char_values = |c| match c {
        'I' => 1,
        'V' => 5,
        'X' => 10,
        'L' => 50,
        'C' => 100,
        'D' => 500,
        'M' => 1000,
        _ => 0,
    };
    let chars: Vec<char> = roman.chars().collect();
    let mut total = 0;
    for i in 0..chars.len() {
        let val = char_values(chars[i]);
        if i + 1 < chars.len() && val < char_values(chars[i + 1]) {
            total -= val;
        } else {
            total += val;
        }
    }
    Ok(total)
}
