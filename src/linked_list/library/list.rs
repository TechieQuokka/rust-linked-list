use crate::linked_list::option::compare::CompareKey;

#[derive(Debug)]
pub struct Node<T> {
  pub data: T,
  pub next: Option<Box<Node<T>>>,
}

pub struct LinkedListType<T> {
  pub(crate) head: Option<Box<Node<T>>>,
  pub(crate) size: usize,
}

pub trait LinkedList<T> {
    fn new() -> Self where Self: Sized;
    fn insert(&mut self, data: T) -> Result<(), &'static str>;
    fn remove<'a>(&mut self, key: CompareKey<'a, T>) -> Result<(), &'static str>;
    fn find<'a>(&'a mut self, key: CompareKey<'a, T>) -> Result<&'a mut Node<T>, &'static str>;
    fn clear(&mut self);
    fn size(&self) -> usize;
    fn delete(&mut self);
}