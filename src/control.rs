use std::io;

pub fn control_fn() {
    let number = 7;

    if number < 5 {
        println!("The number is less than 5");
    } else if number == 5 {
        println!("The number is equal to 5");
    } else {
        println!("The number is greater than 5");
    }

    for i in 0..3 {
        println!("Iteration: {}", i);
    }

    let mut count = 0;
    while count < 3 {
        println!("Count: {}", count);
        count += 1;
    }

    let mut grade = String::new();
    println!("Enter your grade (0-100): ");
    io::stdin()
        .read_line(&mut grade)
        .expect("Failed to read line");

    match grade.trim().parse::<i32>() {
        Ok(90..=100) => println!("Grade: A"),
        Ok(80..=89) => println!("Grade: B"),
        Ok(70..=79) => println!("Grade: C"),
        Ok(60..=69) => println!("Grade: D"),
        Ok(0..=59) => println!("Grade: F"),
        _ => println!("Invalid grade"),
    }

    let mut hp = 5;
    while hp > 0 {
        println!("Player HP: {}", hp);
        hp -= 1;
    }
}