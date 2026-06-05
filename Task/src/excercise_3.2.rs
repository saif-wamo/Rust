// 1. Define what a Node looks like.
// A node can either be an "Element" (like a <div> that has children)
// or "Text" (a leaf node containing actual string data).
enum NodeType {
    Element(String), 
    Text(String),   
}

struct Node {
    node_type: NodeType,
    children: Vec<Node>, 
}

impl Node {
    
    fn new_element(name: &str) -> Self {
        Node {
            node_type: NodeType::Element(name.to_string()),
            children: Vec::new(),
        }
    }

    
    fn new_text(text: &str) -> Self {
        Node {
            node_type: NodeType::Text(text.to_string()),
            children: Vec::new(),
        }
    }
}


// ## Your Assignment: Fill In These Functions

// Your job is to implement the logic inside these three functions using only references. Pay close attention to the types of references requested!

// ### Exercise 1: The Reader (Shared References)
// Use `&Node` to traverse the tree and count how many total text nodes exist. Because you are only reading, you can look at multiple children easily.

// ```rust
fn count_text_nodes(node: &Node) -> usize {
    // TODO: 
    // 1. Check if this node is a Text node. If so, count it!
    // 2. Loop through the children using shared references.
    //    (Hint: Deref coercion turns &Vec<Node> into a slice &[Node] automatically)
    // 3. Recursively call count_text_nodes on each child and sum them up.
    let mut count = 0;
    match &node.node_type {
        NodeType::Text(_) => count += 1, // Count this text node
        NodeType::Element(_) => {
            // Loop through children and count text nodes recursively
            for child in &node.children {
                count += count_text_nodes(child);
            }
        }
    }
    count
}   

fn test_run(){

    let mut root = Node::new_element("div");
    root.children.push(Node::new_text("Hello"));
    
    let mut p = Node::new_element("p");
    p.children.push(Node::new_text("World"));
    
    let span = Node::new_element("span");
    span.children.push(Node::new_text("!"));
    
    p.children.push(span);
    root.children.push(p);

    let total_text_nodes = count_text_nodes(&root);
    println!("Total text nodes in the tree: {}", total_text_nodes); // Should print 3

}
    
