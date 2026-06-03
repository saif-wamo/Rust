use std::collections::HashMap;

#[derive(Debug)]
pub enum FSItem {
    File { size: usize, content: String },
    Directory(Directory),
}

#[derive(Debug, Default)]
pub struct Directory {
    pub items: HashMap<String, FSItem>,
}

pub struct FileSystem {
    pub root: Directory,
}

impl FileSystem {
    pub fn new() -> Self {
        FileSystem {
            root: Directory::default(),
        }
    }

    /// Exercise Part 1: Add a file to the root directory
    pub fn create_file(&mut self, name: &str, content: &str) {
        // TODO: Insert a new FSItem::File into the root directory's HashMap
        // Remember to convert the `&str` name into an owned `String` for the HashMap key
        if self.root.items.contains_key(name) {
            println!("Error: An item with the name '{}' already exists.", name);
            return;
        }
  
        self.root.items.insert(
            name.to_string(),
            FSItem::File {
                size: content.len(),
                content: content.to_string(),
            },
        );
    }

    /// Exercise Part 2: Query using Iterator Chains
    /// Find the names of all files that exceed a certain size.
    pub fn find_files_larger_than(&self, min_size: usize) -> Vec<String> {
        self.root.items.iter()
            // 1. Hint: Use an iterator method to look inside FSItem and check if it's a file
            // 2. Hint: Use `.filter()` to check the size
            // 3. Hint: Use `.map()` to extract just the file name
            // 4. Hint: Use `.collect()` to bundle them into the returning Vec
            .filter(|(_, item)| {
                if let FSItem::File { size, .. } = item {
                    *size > min_size
                } else {
                    false
                }
            })
            .map(|(name, _)| name.clone())
            .collect()

        
    }

    /// Exercise Part 3: Query using Aggregation
    /// Calculate the total size of all files combined in the root directory.
    pub fn calculate_total_size(&self) -> usize {
        self.root.items.iter()
            // 1. Hint: Filter/Map to get the sizes of the files
            // 2. Hint: Use `.fold()` or a similar consuming adapter to sum them up
            .filter_map(|(_, item)| {
                if let FSItem::File { size, .. } = item {
                    Some(*size)
                } else {
                    None
                }
            })
            .fold(0, |acc, size| acc + size)
    }
}

pub fn run() {
    let mut fs = FileSystem::new();

    // Simulating file creation
    fs.create_file("notes.txt", "Rust is awesome!");
    fs.create_file("large_video.mp4", "Imagine a very large binary string here...");
    fs.create_file("config.json", "{}");

    println!("--- Searching for large files ---");
    let large_files = fs.find_files_larger_than(50);
    println!("Large files found: {:?}", large_files);

    println!("--- Calculating total storage ---");
    let total_size = fs.calculate_total_size();
    println!("Total space used: {} bytes", total_size);
}