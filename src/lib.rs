#[cfg(test)]
#[path = "lib_test.rs"]
mod tests;

pub fn to_roman(num: i32) -> Result<String, &'static str> {
    if num == 1 {
        Ok("I".to_string())
    } else if num == 2 {
        Ok("II".to_string())
    } else if num == 3 {
        Ok("III".to_string())
    } else {
        unimplemented!()
    }
}
