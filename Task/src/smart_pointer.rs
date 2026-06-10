use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::Arc;
use std::thread;


fn box_prac() {

    let value = Box::new(100);

    println!("Value on heap: {}", value);
}


fn prac_rc() {

    let theme = Rc::new(String::from("Dark Theme"));

    let button1 = Rc::clone(&theme);
    let button2 = Rc::clone(&theme);

    println!("Button1 uses: {}", button1);
    println!("Button2 uses: {}", button2);

    println!("Reference count: {}", Rc::strong_count(&theme));
}


fn arc_prac() {

    let settings = Arc::new(String::from("Shared Settings"));

    let thread_settings = Arc::clone(&settings);

    let handle = thread::spawn(move || {
        println!("Worker thread: {}", thread_settings);
    });

    handle.join().unwrap();

    println!("Main thread: {}", settings);
}

fn refcell_prac() {

    let counter = RefCell::new(0);

    *counter.borrow_mut() += 1;
    *counter.borrow_mut() += 1;

    println!("Counter = {}", counter.borrow());
}


#[derive(Debug)]
struct AppState {
    counter: u32,
}

fn rc_refcell_prac() {
    
    let state = Rc::new(
        RefCell::new(
            AppState { counter: 0 }
        )
    );

    let widget1 = Rc::clone(&state);
    let widget2 = Rc::clone(&state);

    widget1.borrow_mut().counter += 1;
    widget2.borrow_mut().counter += 5;

    println!("Final State: {:?}", state.borrow());
}


#[derive(Debug)]
struct Widget {
    name: String,
    parent: RefCell<Weak<Widget>>,
}

fn weak_prac() {

    let parent = Rc::new(Widget {
        name: String::from("Window"),
        parent: RefCell::new(Weak::new()),
    });

    let child = Rc::new(Widget {
        name: String::from("Button"),
        parent: RefCell::new(Weak::new()),
    });

    *child.parent.borrow_mut() = Rc::downgrade(&parent);

    match child.parent.borrow().upgrade() {
        Some(parent_widget) => {
            println!(
                "{} parent is {}",
                child.name,
                parent_widget.name
            );
        }
        None => {
            println!("Parent no longer exists");
        }
    }

    println!(
        "Parent strong count = {}",
        Rc::strong_count(&parent)
    );

    println!(
        "Parent weak count = {}",
        Rc::weak_count(&parent)
    );
}



pub fn run() {
    
    // box_prac();
    // prac_rc();
    // arc_prac();
    // refcell_prac();
    // rc_refcell_prac();
    weak_prac();
}
