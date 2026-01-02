pub enum Type {
    Player,
    Enemy,
    NPC,
    Item,
    Block,
    Boss
}

pub struct GameObject {
    pub name: String,
    pub object_type: Type,
    pub health: i32,
    pub damage: i32,
    pub position: (f32, f32),
}

impl GameObject {
    pub fn new(name: &str, object_type: Type, health: i32, damage: i32, position: (f32, f32)) -> Self {
        GameObject {
            name: name.to_string(),
            object_type,
            health,
            damage,
            position,
        }
    }

    pub fn damage(&mut self, amount: i32) {
        self.health -= amount;
        if self.health < 0 {
            self.health = 0;
        }
    }
}

trait Speak {
    fn speak(&self);
}
struct Dog {
    name: String,
    breed: String,
}

impl Speak for Dog {
    fn speak(&self) {
        println!("Woof!");
    }
}

fn objects_fn() {
    let mut player = GameObject::new("Hero", Type::Player, 100, 20, (0.0, 0.0));
    let enemy = GameObject::new("Goblin", Type::Enemy, 50, 10, (5.0, 5.0));

    println!("Player Health: {}", player.health);
    player.damage(enemy.damage);
    println!("Player Health after damage: {}", player.health);

    let dog = Dog {
        name: String::from("Buddy"),
        breed: String::from("Golden Retriever"),
    };
    dog.speak();
}