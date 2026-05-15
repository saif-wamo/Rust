struct Person {
    first_name: String,
    last_name: String,
    age: i32,
}

fn generate_person()-> Person{
    Person {
        first_name: "John".to_string(),
        last_name: "Doe".to_string(),
        age: 30,
    }
}
#[derive(Debug, Clone, PartialEq)]
enum Color {
    Red,
    Green,
    Blue,
}

#[derive(Debug, Clone, PartialEq)]
struct Vehicle {
    make: String,
    model: String,
    year: i32,
    color: Color,
}

impl Vehicle {
    fn change_color(&mut self, new_color: Color) {
        self.color = new_color;
    }
}
fn new_vehicle()-> Vehicle{
    Vehicle {
        make: "Toyota".to_string(),
        model: "Corolla".to_string(),
        year: 2020,
        color: Color::Red,
    }
}

struct vehicle_tuple(String, String, i32);
fn generate_vehicle()-> vehicle_tuple{
    vehicle_tuple("Toyota".to_string(), "Corolla".to_string(), 2020)
}
pub fn test_tuple_struct(){
    let car=generate_vehicle();
    println!("Car's make: {}\nCar's model: {}\nCar's year: {}", car.0, car.1, car.2);
}


pub fn test_struct(){
    let person: Person = generate_person();
    println!("Person's first name: {}\nPerson's last name: {}\nPerson's age: {}", person.first_name, person.last_name, person.age);
    let mut v: Vehicle = new_vehicle();
    println!("{:#?}",v);
    v.change_color(Color::Blue);
    println!("Vehicle's new color: {:?}", v.color);
    let m=v.clone();
    if m==v{
        println!("Both are same");
    }
}