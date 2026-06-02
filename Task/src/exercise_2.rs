enum event {
    Click { callback: Box<dyn Fn() -> ()> },
    KeyPress{ callback: Box<dyn Fn() -> ()> },
    Resize { callback: Box<dyn Fn() -> ()>},
}
pub fn check()->(){
    let mut registry:Vec<event>=Vec::new();
    registry.push(event::Click{callback: Box::new(|| println!("Button clicked!"))});
    registry.push(event::KeyPress{callback: Box::new(|| println!("Key pressed!"))});
    registry.push(event::Resize{callback: Box::new(|| println!("Window resized!"))});
    
    for e in registry{
        match e {
            event::Click{callback}=>callback(),
            event::KeyPress{callback}=>callback(),
            event::Resize{callback}=>callback(),
        }
    }

}
