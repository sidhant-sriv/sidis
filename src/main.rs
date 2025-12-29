use std::collections::{HashMap, HashSet};
use std::io;

enum RedisValue {
    String(String),
    List(Vec<String>),
    Set(HashSet<String>),
}

fn main() {
    let mut storage: HashMap<String, RedisValue> = HashMap::new();

    loop {
        let mut command = String::new();
        io::stdin().read_line(&mut command).expect("Failed to read line");
        let parts: Vec<&str> = command.split_whitespace().collect();

        if parts.is_empty() { continue; }

        match parts[0].to_uppercase().as_str() {
            "SET" => {
                //Check type of value and store accordingly
                
                
                if parts.len() == 3 {
                    storage.insert(parts[1].to_string(), RedisValue::String(parts[2].to_string()));
                    
                    println!("OK");
                }
            }
            "LPUSH" => {
                if parts.len() == 3 {
                    let entry = storage.entry(parts[1].to_string()).or_insert(RedisValue::List(Vec::new()));
                    if let RedisValue::List(list) = entry {
                        list.insert(0, parts[2].to_string());
                        println!("(integer) {}", list.len());
                    } else {
                        println!("ERR: Operation against a key holding the wrong kind of value");
                    }
                }
            }
            "SADD" => {
                if parts.len() == 3 {
                    let entry = storage.entry(parts[1].to_string()).or_insert(RedisValue::Set(HashSet::new()));
                    if let RedisValue::Set(set) = entry {
                        let inserted = set.insert(parts[2].to_string());
                        println!("(integer) {}", if inserted { 1 } else { 0 });
                    } else {
                        println!("ERR: Key type mismatch");
                    }
                }
            }
            "GET" => {
                if parts.len() == 2 {
                    match storage.get(parts[1]) {
                        Some(RedisValue::String(value)) => println!("{}", value),
                        Some(_) => println!("ERR: Operation against a key holding the wrong kind of value"),
                        None => println!("(nil)"),
                    }
                }
            }
            _ => println!("ERR: Unknown command"),
        }
    }
}
