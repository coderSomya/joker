use std::fmt::Debug;

#[derive(Clone)]
pub struct Node<T> {
    pub value: T,
    pub next: Option<Box<Node<T>>>,
}

#[derive(Clone)]
pub struct LinkedList<T> {
    pub head: Option<Box<Node<T>>>,
}

impl<T: Debug> LinkedList<T> {
    pub fn print_list(&self) {
        let mut current = self.head.as_ref();

        while let Some(node) = current {
            print!("{:?} -> ", node.value);
            current = node.next.as_ref();
        }

        println!("");
    }
}

impl<T: PartialEq> LinkedList<T> {
    pub fn from_vec(values: Vec<T>) -> Self {
        let mut head = None;

        for value in values.into_iter().rev() {
            head = Some(Box::new(Node {
                value,
                next: head,
            }));
        };

        Self { head }
    }

    pub fn remove(&mut self, value: &T) -> bool{
        let mut curr = &mut self.head;
        loop {
            match curr {
                Some(boxed_node) if &boxed_node.value == value => {
                    *curr = boxed_node.next.take();
                    return true;
                }
                Some(boxed_node) => {
                    curr = &mut boxed_node.next;
                }
                None => return false,
            }
        }
    }
}

// #[derive(Clone)]
// pub struct CircularLinkedList<T>{
//     head: Option<Box<Node<T>>>,
// }

// impl<T> CircularLinkedList<T>{
//     pub fn from_ll(mut ll: LinkedList<T>) -> Self {
//         let mut head = ll.head.take();

//         // empty list
//         if head.is_none() {
//             return Self { head: None };
//         }

//         // find tail
//         let mut tail = head.as_mut().unwrap().as_mut();
//         while let Some(ref mut next) = tail.next {
//             tail = next.as_mut();
//         }

//         // link tail → head (circular)
//         let raw_head_clone = head.clone();
//         tail.next = raw_head_clone;

//         Self { head }
//     }
// }

// impl<T: Debug> CircularLinkedList<T> {
//     pub fn print(&self) {
//         if self.head.is_none() {
//             println!("(empty)");
//             return;
//         }

//         let mut curr = self.head.as_ref();
//         let start_ptr = self.head.as_ref().unwrap().as_ref() as *const Node<T>;

//         loop {
//             if let Some(node) = curr {
//                 print!("{:?} -> ", node.value);

//                 curr = node.next.as_ref();

//                 // stop when pointer cycles back
//                 if let Some(next) = curr {
//                     if (next.as_ref() as *const Node<T>) == start_ptr {
//                         break;
//                     }
//                 }
//             }
//         }

//         println!("(back to head)");
//     }
// }

#[test]
fn test_ll_create(){
    use super::*;

    let mut values: Vec<String> = Vec::new();

    values.push("somya".to_string());
    values.push("aditya".to_string());
    values.push("nishant".to_string());


    let ll: LinkedList<String> = LinkedList::from_vec(values);
    ll.print_list();
}


// #[test]
// fn test_cll_create(){
//       use super::*;

//     let mut values: Vec<String> = Vec::new();

//     values.push("somya".to_string());
//     values.push("aditya".to_string());
//     values.push("nishant".to_string());


//     let ll: LinkedList<String> = LinkedList::from_vec(values);
//     let cll: CircularLinkedList<String> = CircularLinkedList::from_ll(ll.clone());

//     cll.print();
// }

#[test]
fn test_remove_string() {
    // create list: ["a", "b", "c"]
    let mut ll = LinkedList::from_vec(vec![
        "a".to_string(),
        "b".to_string(),
        "c".to_string(),
    ]);

    ll.print_list();
    // remove "b"
    assert!(ll.remove(&"b".to_string()));

    // print for debugging
    ll.print_list();

    // verify list is now: ["a", "c"]
    let mut values = Vec::new();
    let mut curr = ll.head.as_ref();

    while let Some(node) = curr {
        values.push(node.value.clone());
        curr = node.next.as_ref();
    }

    assert_eq!(values, vec!["a".to_string(), "c".to_string()]);
}
