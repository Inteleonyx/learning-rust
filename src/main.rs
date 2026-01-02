fn main() {
    let name: String = String::from("Inteleonyx");
    let year: i32 = 2026;
    let money: f32 = 1500.75;

    println!("Hello, {}! The year is {}. You have {} dollars", name, year, money);

    let grade: i32 = 10;
    if grade >= 9 {
        println!("You passed with a high grade!");
    } else if grade >= 6 {
        println!("You passed.");
    } else {
        println!("You failed.");
    }

    let array: [i32; 4] = [1,2,3,4];

    for x in array {
        match x {
            1 => println!("One"),
            2 => println!("Two"),
            3 => println!("Three"),
            4 => println!("Other number"),
            _ => println!("Unknown number"),
        }
    }

    
}
