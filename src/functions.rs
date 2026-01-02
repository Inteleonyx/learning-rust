pub fn functions_fn(a: i32, b: i32) -> i32 {
    println!("Sum: {}", sum(a, b));
    sum(a, b)
}

fn sum(a: i32, b: i32) -> i32 {
    a + b
}