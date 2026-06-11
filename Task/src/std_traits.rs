use std::collections::{HashMap, HashSet};
use std::fmt;
use std::hash::{Hash, Hasher};

#[derive(Debug, Eq)]
struct SuperId {
    value: String,
    tag: u32,
}
struct Bird {
    name: String,
    species: String,
}
impl fmt::Display for Bird {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} the {}", self.name, self.species)
    }
}

impl fmt::Display for SuperId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Formats as "VALUE#TAG" (e.g., "USER#100")
        write!(f, "{}#{}", self.value, self.tag)
    }
}

impl From<&str> for SuperId {
    fn from(s: &str) -> Self {
        let parts: Vec<&str> = s.split('#').collect();
        let value = parts.get(0).unwrap_or(&"UNKNOWN").to_string();
        let tag = parts.get(1).and_then(|t| t.parse().ok()).unwrap_or(0);
        
        SuperId { value, tag }
    }
}

impl PartialEq for SuperId {
    fn eq(&self, other: &Self) -> bool {
        self.value.to_lowercase() == other.value.to_lowercase() && self.tag == other.tag
    }
}

impl Hash for SuperId {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.value.to_lowercase().hash(state);
        self.tag.hash(state);
    }
}


impl Default for SuperId {
    fn default() -> Self {
        SuperId {
            value: "GUEST".to_string(),
            tag: 9999,
        }
    }
}


impl Iterator for SuperId {
    type Item = SuperId;

    fn next(&mut self) -> Option<Self::Item> {
        if self.tag >= 10002 { 
            None 
        } else {
            self.tag += 1;
            
            Some(SuperId {
                value: self.value.clone(),
                tag: self.tag,
            })
        }
    }
}


pub fn run() {
    
    let default_id = SuperId::default();
    println!("1. Default: {:?}", default_id); 

    
    let id1 = SuperId::from("Admin#1000"); 
    let id2: SuperId = "admin#1000".into(); 


    println!("2. Display: {}", id1); 
    println!("3. Debug: {:?}", id1);  


    println!("4. PartialEq (Case Insensitive): {}", id1 == id2); 

    
    // let mut session_registry = HashSet::new();
    // session_registry.insert(id1);

    

    // println!("5. Hash Registry Contains Duplicates: {}", session_registry.contains(&id2));

    let mut myhash=HashMap::new();
    myhash.insert(id1,1);

    

    let mut id =SuperId::from("User#10000"); 
    for i in id{
        println!("6. Iteration: {}", i);
    }
}