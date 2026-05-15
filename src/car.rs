use rand::{RngExt};

pub struct Car {
    pub name: String,
    pub distance: u8,
}

impl Car {
    pub fn new(name : String) -> Self{
        Self {
            name,
            distance: 0,
        }
    }

    pub fn drive(&mut self) {
        let mut rng = rand::rng();
        if rng.random_bool(0.5) {
            self.distance += 1;
            println!("{} is moving", self.name)
        }else { println!("{} is stopped", self.name)}

        println!("{} is moved distance = {}", self.name, self.distance);
    }
}