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
    if roman.is_empty() {
        return Err("invalid Roman numeral");
    }

    let mut chars = roman.chars().peekable();
    let mut total = 0;

    // 1. Thousands: M{0,3}
    let mut m_count = 0;
    while chars.peek() == Some(&'M') {
        m_count += 1;
        if m_count > 3 {
            return Err("invalid Roman numeral");
        }
        total += 1000;
        chars.next();
    }

    // 2. Hundreds: CM | CD | D?C{0,3}
    if chars.peek() == Some(&'C') {
        chars.next();
        if chars.peek() == Some(&'M') {
            total += 900;
            chars.next();
        } else if chars.peek() == Some(&'D') {
            total += 400;
            chars.next();
        } else {
            total += 100;
            let mut c_count = 1;
            while chars.peek() == Some(&'C') {
                c_count += 1;
                if c_count > 3 {
                    return Err("invalid Roman numeral");
                }
                total += 100;
                chars.next();
            }
        }
    } else if chars.peek() == Some(&'D') {
        total += 500;
        chars.next();
        let mut c_count = 0;
        while chars.peek() == Some(&'C') {
            c_count += 1;
            if c_count > 3 {
                return Err("invalid Roman numeral");
            }
            total += 100;
            chars.next();
        }
    }

    // 3. Tens: XC | XL | L?X{0,3}
    if chars.peek() == Some(&'X') {
        chars.next();
        if chars.peek() == Some(&'C') {
            total += 90;
            chars.next();
        } else if chars.peek() == Some(&'L') {
            total += 40;
            chars.next();
        } else {
            total += 10;
            let mut x_count = 1;
            while chars.peek() == Some(&'X') {
                x_count += 1;
                if x_count > 3 {
                    return Err("invalid Roman numeral");
                }
                total += 10;
                chars.next();
            }
        }
    } else if chars.peek() == Some(&'L') {
        total += 50;
        chars.next();
        let mut x_count = 0;
        while chars.peek() == Some(&'X') {
            x_count += 1;
            if x_count > 3 {
                return Err("invalid Roman numeral");
            }
            total += 10;
            chars.next();
        }
    }

    // 4. Ones: IX | IV | V?I{0,3}
    if chars.peek() == Some(&'I') {
        chars.next();
        if chars.peek() == Some(&'X') {
            total += 9;
            chars.next();
        } else if chars.peek() == Some(&'V') {
            total += 4;
            chars.next();
        } else {
            total += 1;
            let mut i_count = 1;
            while chars.peek() == Some(&'I') {
                i_count += 1;
                if i_count > 3 {
                    return Err("invalid Roman numeral");
                }
                total += 1;
                chars.next();
            }
        }
    } else if chars.peek() == Some(&'V') {
        total += 5;
        chars.next();
        let mut i_count = 0;
        while chars.peek() == Some(&'I') {
            i_count += 1;
            if i_count > 3 {
                return Err("invalid Roman numeral");
            }
            total += 1;
            chars.next();
        }
    }

    if chars.peek().is_some() {
        return Err("invalid Roman numeral");
    }

    Ok(total)
}
