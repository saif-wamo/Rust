enum Event {
    Click { callback: Box<dyn Fn() -> ()> },
    KeyPress{ callback: Box<dyn Fn() -> ()> },
    Resize { callback: Box<dyn Fn() -> ()>},
}
pub fn check()->(){
    let mut registry:Vec<Event>=Vec::new();
    registry.push(Event::Click{callback: Box::new(|| println!("Button clicked!"))});
    registry.push(Event::KeyPress{callback: Box::new(|| println!("Key pressed!"))});
    registry.push(Event::Resize{callback: Box::new(|| println!("Window resized!"))});
    
    for e in registry{
        match e {
            Event::Click{callback}=>callback(),
            Event::KeyPress{callback}=>callback(),
            Event::Resize{callback}=>callback(),
        }
    }

}
