fn add_numbers(x: i32, y: i32) -> i32 {
    x + y
}

fn main() {
    println!("Hello, world!");
    let x = 35;
    let y = 10;
    println!(
        "x = {}, y = {}, x + y = {}",
        x,
        y,
        add_numbers(x, y)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_numbers() {
        assert_eq!(20, add_numbers(10, 10));
    }
}