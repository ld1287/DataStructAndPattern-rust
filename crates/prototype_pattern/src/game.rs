#[derive(Clone)]
struct GameCharacter {
    name: String,
    health: u32,
    strength: u32,
    position: (i32, i32),
}

impl GameCharacter {
    fn new(name: &str, health: u32, strength: u32, position: (i32, i32)) -> Self {
        GameCharacter {
            name: name.to_string(),
            health,
            strength,
            position,
        }
    }
    fn move_to(&mut self, x: i32, y: i32) {
        self.position = (x, y);
    }
}

#[test]
fn test_game() {
    let prototype_character = GameCharacter::new("Warrior", 100, 75, (0, 0));
    let mut character1 = prototype_character.clone();
    character1.move_to(10, 15);

    let mut character2 = prototype_character.clone();
    character2.move_to(-5, 25);

    println!(
        "Character 1: {} at position {:?}",
        character1.name, character1.position
    );
    println!(
        "Character 2: {} at position {:?}",
        character2.name, character2.position
    );
}
