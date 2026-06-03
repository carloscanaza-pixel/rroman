use roman::{from_roman, to_roman};
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Uso: {} <entero o número romano>", args[0]);
        process::exit(1);
    }
    let input = &args[1];
    if let Ok(num) = input.parse::<i32>() {
        match to_roman(num) {
            Ok(r) => println!("{}", r),
            Err(e) => {
                eprintln!("Error: {}", e);
                process::exit(1);
            }
        }
    } else {
        match from_roman(input) {
            Ok(num) => println!("{}", num),
            Err(e) => {
                eprintln!("Error: {}", e);
                process::exit(1);
            }
        }
    }
}
