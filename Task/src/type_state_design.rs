struct Empty;
struct Filled { items: Vec<String> }
struct Paid;

struct Cart<State> {
    state: State,
}

impl Cart<Empty> {
    pub fn new() -> Self {
        Cart { state: Empty }
    }

    pub fn add_items(self, items: Vec<String>) -> Cart<Filled> {
        // We consume the old cart and return a brand new state!
        Cart { state: Filled { items } }
    }
}

impl Cart<Filled> {
    pub fn pay(self) -> Cart<Paid> {
        println!("Processing payment for items...");
        Cart { state: Paid }
    }
}

pub fn run() {
    let cart = Cart::new();
    
    let filled_cart = cart.add_items(vec!["Rust Book".to_string()]);
    let final_cart = filled_cart.pay(); 

}