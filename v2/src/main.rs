/*
This is a calculator script. It has the following features:
* Addition
* Subtraction
* Multiplication
* Division

*/

fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn subtract(a: i32, b: i32) -> i32 {
    a - b
}

fn multiply(a: i32, b: i32) -> i32 {
    a * b
}
fn divide(a: i32, b: i32) -> i32 {
    a / b
}

fn power(a: u32, b: u32) -> u32 {
    a.pow(b)
}

//test code here with unit test macro
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add() {
        assert_eq!(add(1, 2), 3);
    }
    #[test]
    fn test_subtract() {
        assert_eq!(subtract(3, 2), 1);
    }
    #[test]
    fn test_multiply() {
        assert_eq!(multiply(2, 3), 6);
    }
    #[test]
    fn test_divide() {
        assert_eq!(divide(10, 5), 2);
    }
    #[test]
    fn test_power() {
        assert_eq!(power(2, 3), 8);
    }
}

fn main() 

{
    let a = 2;
    let b = 3;
    // let operation = "multiply";
    let operation = std::env::args().nth(1).unwrap_or_default("add");  // Empty string if no args
    let result = match operation {
        "add" => add(a, b),
        "subtract" => subtract(a, b),
        "multiply" => multiply(a, b),
        "divide" => divide(a, b),
        "power" => power(a.try_into().unwrap(), b.try_into().unwrap())
            .try_into()
            .unwrap(),
        _ => panic!("Unknown operation: {}", operation),
    };

    let sum = add(a, b);
    let difference = subtract(a, b);
    let product = multiply(a, b);
    let quotient = divide(a, b);
    let exponential = power(a.try_into().unwrap(), b.try_into().unwrap());
    println!("Sum: {}", sum);
    println!("Difference: {}", difference);
    println!("Product: {}", product);
    println!("Quotient: {}", quotient);
    println!("Exponent: {}", exponential);
    println!("Result: {}", result);
}


