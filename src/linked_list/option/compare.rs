pub enum CompareKey<'a, T> {
    Index(usize),
    Value(&'a T),
    Predicate(Box<dyn Fn(&T) -> bool + 'a>),
}
