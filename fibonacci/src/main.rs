use std::io;

fn main() {
    let mut n = String::new();

    println!("Enter n.");

    io::stdin().read_line(&mut n).expect("Failed to read line");

    let n: u32 = n.trim().parse().expect("Please enter a valid integer");

    println!("The {n}th Fibonacci number is {}", fibonacci(n));
}

fn fibonacci(n: u32) -> u64 {
    if n < 2 {
        return 1;
    }

    fibonacci(n - 1) + fibonacci(n - 2)
}
