pub fn variables_fn() {
    let x: i32 = 42;
    let y: f64 = 3.14;
    let is_active: bool = true;
    let name: &str = "Rust";
    let another_name = String::from("Programming");

    println!("Integer: {}", x);
    println!("Float: {}", y);
    println!("Boolean: {}", is_active);
    println!("String: {}", name);
    println!("Another String: {}", another_name);
}