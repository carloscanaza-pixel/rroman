#[cfg(test)]
#[path = "lib_test.rs"]
mod tests;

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
    let mut total = 0;
    for c in roman.chars() {
        if c == 'I' {
            total += 1;
        } else {
            unimplemented!()
        }
    }
    Ok(total)
}
