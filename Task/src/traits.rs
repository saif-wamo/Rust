struct mamamal{
    name: String,
    sound: String,
}
struct bird {
    name: String,
    sound: String,
}
trait Fly {
    fn fly(&self) -> String {
        println!("Animal can fly");
    }
}
trait Animal {
    fn make_sound(&self) -> String{
        println!("Animal makes a sound");
    }
}
impl Animal for mamamal {
    fn make_sound(&self) -> String {
        self.sound.clone()
    }
}

impl Animal for bird {
    fn make_sound(&self) -> String {
        self.sound.clone()
    }
}

impl Fly for bird {
    fn fly(&self) -> String {
        format!("{} is flying!", self.name)
    }
}

fn display_animal<T: Animal>(animal: T) {
    println!("{} says {}", animal.name, animal.make_sound());
}
fn display_bird(T:&(impl Fly+Animal)){
    println!("{}",T.fly());
}

pub fn test_trait(){
    let dog = mamamal {
        name: "Buddy".to_string(),
        age: 5,
        sound: "Woof".to_string(),
    };
    let cat = mamamal {
        name: "Whiskers".to_string(),
        age: 3,
        sound: "Meow".to_string(),
    };
    let parrot = bird {
        name: "Polly".to_string(),
        age: 2,
        sound: "Squawk".to_string(),
    };

    println!("{} says {}", dog.name, dog.make_sound());
    println!("{} says {}", cat.name, cat.make_sound());
    println!("{} says {}", parrot.name, parrot.make_sound(), parrot.fly());
}
