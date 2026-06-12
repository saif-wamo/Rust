#[derive(Debug)]
pub struct Button {
    text: String,
    width: u32,
    height: u32,
}


pub struct ButtonBuilder {
    text: Option<String>,
    width: u32,
    height: u32,  
}

impl ButtonBuilder {
    pub fn new() -> Self {
        ButtonBuilder { text: None, width: 100, height: 50 }
    }

    pub fn text(mut self, text: &str) -> Self {
        self.text = Some(text.to_string());
        self
    }

    pub fn size(mut self, width: u32, height: u32) -> Self {
        self.width = width;
        self.height = height;
        self
    }
    pub fn build(self) -> Result<Button, String> {
        let text = self.text.ok_or("Text is required for a Button")?;
        Ok(Button { text, width: self.width, height: self.height })
    }
}


pub fn run() {
    let my_button = ButtonBuilder::new()
        .text("Click")
        .size(200, 100)
        .build()
        .unwrap();
    
    println!("{:?}", my_button);
}