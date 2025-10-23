use crate::linked_list::library::list::{LinkedList, LinkedListType, Node};
use crate::linked_list::option::compare::CompareKey;

impl<T: Clone + PartialEq + Default> LinkedList<T> for LinkedListType<T> {

    fn new() -> Self {
        let node = Box::new(Node {
            data: T::default(),
            next: None,
        });
        LinkedListType {
            head: Some(node),
            size: 0,
        }
    }

    fn insert(&mut self, data: T) -> Result<(), &'static str> {

        if self.head.is_none() {
            return Err("head node is none.");
        }

        let head_node: &mut Box<Node<T>> = self.head.as_mut().unwrap();
        let mut new_node: Box<Node<T>> = Box::new(Node { data, next: None });

        new_node.next = head_node.next.take();
        head_node.next = Some(new_node);

        self.size += 1;
        Ok(())
    }

    fn remove<'a>(&mut self, key: CompareKey<'a, T>) -> Result<(), &'static str> {

        if self.head.is_none() {
            return Err("head node is none.");
        }

        let previous_node = match key {
            CompareKey::Index(index) => {

                if index >= self.size { return Err("out of range"); }
                self.get_previous_node_by_index(index)
            },
            CompareKey::Value(value) => self.get_previous_node_by_value(value),
            CompareKey::Predicate(predicate) => self.get_previous_node_by_predicate(predicate)
        };

        let previous = previous_node.ok_or("Not found.")?;
        let mut delete_node = previous.next.take().ok_or("Node to delete not found.")?;

        previous.next = delete_node.next.take();
        self.size -= 1;
        // delete_node는 여기서 자동으로 drop됨

        Ok(())
    }

    fn find<'a>(&'a mut self, key: CompareKey<'a, T>) -> Result<&'a mut Node<T>, &'static str> {

        if self.head.is_none() {
            return Err("head node is none.");
        }

        let previous_node = match key {
            CompareKey::Index(index) => {
                if index >= self.size { return Err("out of range"); }
                self.get_previous_node_by_index(index)
            },
            CompareKey::Value(value) => self.get_previous_node_by_value(value),
            CompareKey::Predicate(predicate) => self.get_previous_node_by_predicate(predicate)
        };

        let previous = previous_node.ok_or("Not found.")?;

        previous.next
            .as_mut()
            .ok_or("Node not found.")
            .map(|boxed_node| &mut **boxed_node)
    }

    fn clear(&mut self) {
        if let Some(ref mut head_node) = self.head {
            // head 노드의 next를 take()로 가져오면 모든 연결된 노드들이
            // 자동으로 drop되어 메모리에서 해제됨
            head_node.next = None;
            self.size = 0;
        }
    }

    fn delete(&mut self) {
        // 모든 노드 제거 (head 포함)
        self.head = None;
        self.size = 0;
    }

    fn size(&self) -> usize {
        self.size
    }
}

impl<T> LinkedListType<T> {

    fn get_previous_node_by_index(&mut self, index: usize) -> Option<&mut Box<Node<T>>> {

        let mut previous = self.head.as_mut().unwrap();

        for _ in 0..index {
            previous = previous.next.as_mut().unwrap();
        }

        Some(previous)
    }

    fn get_previous_node_by_value(&mut self, value: &T) -> Option<&mut Box<Node<T>>>
    where
        T: PartialEq
    {
        let mut previous = self.head.as_mut().unwrap();

        while let Some(ref current) = previous.next {
            if &current.data == value {
                return Some(previous);
            }
            previous = previous.next.as_mut().unwrap();
        }

        None
    }

    fn get_previous_node_by_predicate<'a>(&mut self, compare: Box<dyn Fn(&T) -> bool + 'a>) -> Option<&mut Box<Node<T>>> {

        let mut previous = self.head.as_mut().unwrap();

        while let Some(ref current) = previous.next {
            if compare(&current.data) {
                return Some(previous);
            }
            previous = previous.next.as_mut().unwrap();
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_list_is_empty() {
        let list: LinkedListType<i32> = LinkedList::new();
        assert_eq!(list.size(), 0);
        assert!(list.head.is_some()); // head 노드는 존재
    }

    #[test]
    fn test_insert_single_element() {
        let mut list: LinkedListType<i32> = LinkedList::new();
        assert!(list.insert(10).is_ok());
        assert_eq!(list.size(), 1);
    }

    #[test]
    fn test_insert_multiple_elements() {
        let mut list: LinkedListType<i32> = LinkedList::new();
        list.insert(10).unwrap();
        list.insert(20).unwrap();
        list.insert(30).unwrap();
        assert_eq!(list.size(), 3);
    }

    #[test]
    fn test_find_by_index() {
        let mut list: LinkedListType<i32> = LinkedList::new();
        list.insert(10).unwrap();
        list.insert(20).unwrap();
        list.insert(30).unwrap();

        // 삽입 순서: 30 -> 20 -> 10
        let node = list.find(CompareKey::Index(0)).unwrap();
        assert_eq!(node.data, 30);

        let node = list.find(CompareKey::Index(1)).unwrap();
        assert_eq!(node.data, 20);

        let node = list.find(CompareKey::Index(2)).unwrap();
        assert_eq!(node.data, 10);
    }

    #[test]
    fn test_find_by_index_out_of_range() {
        let mut list: LinkedListType<i32> = LinkedList::new();
        list.insert(10).unwrap();

        let result = list.find(CompareKey::Index(1));
        assert!(result.is_err());
        if let Err(msg) = result {
            assert_eq!(msg, "out of range");
        }
    }

    #[test]
    fn test_find_by_value() {
        let mut list: LinkedListType<i32> = LinkedList::new();
        list.insert(10).unwrap();
        list.insert(20).unwrap();
        list.insert(30).unwrap();

        let node = list.find(CompareKey::Value(&20)).unwrap();
        assert_eq!(node.data, 20);
    }

    #[test]
    fn test_find_by_value_not_found() {
        let mut list: LinkedListType<i32> = LinkedList::new();
        list.insert(10).unwrap();
        list.insert(20).unwrap();

        let result = list.find(CompareKey::Value(&99));
        assert!(result.is_err());
        if let Err(msg) = result {
            assert_eq!(msg, "Not found.");
        }
    }

    #[test]
    fn test_find_by_predicate() {
        let mut list: LinkedListType<i32> = LinkedList::new();
        list.insert(10).unwrap();
        list.insert(20).unwrap();
        list.insert(30).unwrap();

        let node = list.find(CompareKey::Predicate(Box::new(|x| *x > 15 && *x < 25))).unwrap();
        assert_eq!(node.data, 20);
    }

    #[test]
    fn test_find_by_predicate_not_found() {
        let mut list: LinkedListType<i32> = LinkedList::new();
        list.insert(10).unwrap();
        list.insert(20).unwrap();

        let result = list.find(CompareKey::Predicate(Box::new(|x| *x > 100)));
        assert!(result.is_err());
    }

    #[test]
    fn test_remove_by_index() {
        let mut list: LinkedListType<i32> = LinkedList::new();
        list.insert(10).unwrap();
        list.insert(20).unwrap();
        list.insert(30).unwrap();

        assert_eq!(list.size(), 3);

        // 인덱스 1 제거 (값 20)
        assert!(list.remove(CompareKey::Index(1)).is_ok());
        assert_eq!(list.size(), 2);

        // 남은 값 확인
        let node = list.find(CompareKey::Index(0)).unwrap();
        assert_eq!(node.data, 30);

        let node = list.find(CompareKey::Index(1)).unwrap();
        assert_eq!(node.data, 10);
    }

    #[test]
    fn test_remove_by_index_out_of_range() {
        let mut list: LinkedListType<i32> = LinkedList::new();
        list.insert(10).unwrap();

        let result = list.remove(CompareKey::Index(5));
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "out of range");
    }

    #[test]
    fn test_remove_by_value() {
        let mut list: LinkedListType<i32> = LinkedList::new();
        list.insert(10).unwrap();
        list.insert(20).unwrap();
        list.insert(30).unwrap();

        assert!(list.remove(CompareKey::Value(&20)).is_ok());
        assert_eq!(list.size(), 2);

        // 삭제된 값을 찾으려고 하면 실패
        let result = list.find(CompareKey::Value(&20));
        assert!(result.is_err());
    }

    #[test]
    fn test_remove_by_value_not_found() {
        let mut list: LinkedListType<i32> = LinkedList::new();
        list.insert(10).unwrap();

        let result = list.remove(CompareKey::Value(&99));
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Not found.");
    }

    #[test]
    fn test_remove_by_predicate() {
        let mut list: LinkedListType<i32> = LinkedList::new();
        list.insert(10).unwrap();
        list.insert(20).unwrap();
        list.insert(30).unwrap();

        assert!(list.remove(CompareKey::Predicate(Box::new(|x| *x == 20))).is_ok());
        assert_eq!(list.size(), 2);
    }

    #[test]
    fn test_clear() {
        let mut list: LinkedListType<i32> = LinkedList::new();
        list.insert(10).unwrap();
        list.insert(20).unwrap();
        list.insert(30).unwrap();

        assert_eq!(list.size(), 3);

        list.clear();

        assert_eq!(list.size(), 0);
        assert!(list.head.is_some()); // head 노드는 남아있음
    }

    #[test]
    fn test_delete() {
        let mut list: LinkedListType<i32> = LinkedList::new();
        list.insert(10).unwrap();
        list.insert(20).unwrap();

        list.delete();

        assert_eq!(list.size(), 0);
        assert!(list.head.is_none()); // head 노드도 제거됨
    }

    #[test]
    fn test_insert_after_clear() {
        let mut list: LinkedListType<i32> = LinkedList::new();
        list.insert(10).unwrap();
        list.insert(20).unwrap();

        list.clear();
        assert_eq!(list.size(), 0);

        // clear 후에도 insert 가능
        assert!(list.insert(30).is_ok());
        assert_eq!(list.size(), 1);
    }

    #[test]
    fn test_insert_after_delete_fails() {
        let mut list: LinkedListType<i32> = LinkedList::new();
        list.insert(10).unwrap();

        list.delete();

        // delete 후에는 head가 없어서 insert 실패
        let result = list.insert(20);
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "head node is none.");
    }

    #[test]
    fn test_remove_all_elements() {
        let mut list: LinkedListType<i32> = LinkedList::new();
        list.insert(10).unwrap();
        list.insert(20).unwrap();
        list.insert(30).unwrap();

        assert!(list.remove(CompareKey::Index(0)).is_ok());
        assert!(list.remove(CompareKey::Index(0)).is_ok());
        assert!(list.remove(CompareKey::Index(0)).is_ok());

        assert_eq!(list.size(), 0);
    }

    #[test]
    fn test_string_type() {
        let mut list: LinkedListType<String> = LinkedList::new();
        list.insert("Hello".to_string()).unwrap();
        list.insert("World".to_string()).unwrap();

        let hello = "Hello".to_string();
        let node = list.find(CompareKey::Value(&hello)).unwrap();
        assert_eq!(node.data, "Hello");

        let world = "World".to_string();
        assert!(list.remove(CompareKey::Value(&world)).is_ok());
        assert_eq!(list.size(), 1);
    }

    #[test]
    fn test_modify_found_node() {
        let mut list: LinkedListType<i32> = LinkedList::new();
        list.insert(10).unwrap();
        list.insert(20).unwrap();
        list.insert(30).unwrap();

        // 노드를 찾아서 값 수정
        let node = list.find(CompareKey::Index(1)).unwrap();
        node.data = 99;

        // 수정된 값 확인
        let node = list.find(CompareKey::Index(1)).unwrap();
        assert_eq!(node.data, 99);
    }

    #[test]
    fn test_complex_predicate() {
        let mut list: LinkedListType<i32> = LinkedList::new();
        for i in 1..=10 {
            list.insert(i).unwrap();
        }

        // 짝수 찾기
        let node = list.find(CompareKey::Predicate(Box::new(|x| *x % 2 == 0 && *x > 5))).unwrap();
        assert!(node.data % 2 == 0);
        assert!(node.data > 5);
    }

    #[test]
    fn test_empty_list_operations() {
        let mut list: LinkedListType<i32> = LinkedList::new();

        // 빈 리스트에서 find 시도
        let result = list.find(CompareKey::Index(0));
        assert!(result.is_err());

        // 빈 리스트에서 remove 시도
        let result = list.remove(CompareKey::Index(0));
        assert!(result.is_err());
    }
}
