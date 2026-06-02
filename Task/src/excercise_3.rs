// 1. Define the enum using Unit, Tuple, and Struct variants directly
pub enum Component {
    Label(String),               
    Button {                     
        text: String, 
        is_enabled: bool 
    }, 
    Slider {                    
        current_value: f64, 
        max_value: f64 
    }, 
    Divider,                     
}

pub fn render_component(component: &Component) {
    match component {
        Component::Label(text) => {
            println!("{}", text);
        }
        Component::Button { text, is_enabled } => {
            if *is_enabled {
                println!("[ {} ] (Active)", text);
            } else {
                println!("[ {} ] (Disabled)", text);
            }
        }
        Component::Slider { current_value, max_value } => {
            println!("Progress: {} / {}", current_value, max_value);
        }
        Component::Divider => {
            println!("-----------------------");
        }
    }
}