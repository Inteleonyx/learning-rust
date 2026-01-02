mod variables;
mod control;
mod functions;
mod objects;

fn main() {
    println!("Hello, world!");
    variables::variables_fn();
    control::control_fn();
    functions::functions_fn(1, 2);
    objects::objects_fn();
}