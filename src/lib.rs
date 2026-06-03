#[cfg(test)]
#[path = "lib_test.rs"]
mod tests;

pub fn to_roman(mut num: i32) -> Result<String, &'static str> {
    let mappings = [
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
