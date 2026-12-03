use std::{collections::HashMap, fs};

fn main() {
    let mut map: HashMap<String, i32> = HashMap::new();
    let numbers = fs::read_to_string("numbers").unwrap();
    let numbers: Vec<&str> = numbers.lines().collect();
    for num in numbers {
        let count = map.entry(String::from(num)).or_insert(0);
        *count += 1;
    }
}
