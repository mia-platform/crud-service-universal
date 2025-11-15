fn main() {
    let test1 = "module.exports={ test: 1 }";
    println!("String: '{}'", test1);
    for (i, c) in test1.chars().enumerate() {
        println!("Index {}: '{}'", i, c);
    }
    
    println!("\nLooking for opening brace:");
    if let Some(pos) = test1.find('{') {
        println!("Found opening brace at position: {}", pos);
    }
    
    let test2 = "{ test: 1 }";
    println!("\nString: '{}'", test2);
    for (i, c) in test2.chars().enumerate() {
        println!("Index {}: '{}'", i, c);
    }
    
    println!("\nLooking for closing brace:");
    let mut brace_count = 0;
    for (i, c) in test2.chars().enumerate() {
        match c {
            '{' => brace_count += 1,
            '}' => {
                brace_count -= 1;
                if brace_count == 0 {
                    println!("Found matching closing brace at position: {}", i);
                    break;
                }
            }
            _ => {}
        }
    }
}
