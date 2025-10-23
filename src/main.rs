mod linked_list;

use crate::linked_list::library::list::{LinkedList, LinkedListType, Node};
use crate::linked_list::option::compare::CompareKey;

fn display_linked_list (current: &Node<i32>, size: usize) -> () {
    let mut current = current;

    for _ in 0..size {
        print!("[{}] -> ", current.data);
        if let Some(ref next_node) = current.next {
            current = next_node;
        } else {
            break;
        }
    }
    println!("None");
}

fn main() {

    let mut my_list: Box<dyn LinkedList<i32>> = Box::new(LinkedListType::new());
    
    for number in 1..11 {

        let _ = my_list.insert(number * 10);
    }

    let size = my_list.size();
    if let Ok(node) = my_list.find(CompareKey::Index(0)) {
        display_linked_list(node, size);
    }

    let data = 30;
    let _ = my_list.remove(CompareKey::Value(&data));
    let _ = my_list.remove(CompareKey::Predicate(Box::new(|value| *value == 50)));
    let _ = my_list.remove(CompareKey::Index(5));

    let size = my_list.size();
    if let Ok(node) = my_list.find(CompareKey::Index(0)) {
        display_linked_list(node, size);
    }

    my_list.clear();
    my_list.delete();
}