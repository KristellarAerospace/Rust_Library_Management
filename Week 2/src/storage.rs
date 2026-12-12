use std::sync::{Arc, Mutex};

pub trait HasId {
    fn id(&self) -> u32;
}

pub fn find_by_id<T, F>(items: &[T], id: u32, get_id: F) -> Option<&T>
where
    F: Fn(&T) -> u32,
{
    items.iter().find(|item| get_id(item) == id)
}

pub trait Repository<T: HasId> {
    fn add(&mut self, item: T) -> Result<(), T>;
    fn get(&self, id: u32) -> Option<&T>;
    fn get_mut(&mut self, id: u32) -> Option<&mut T>;
    fn all(&self) -> &[T];

    fn contains(&self, id: u32) -> bool {
        self.get(id).is_some()
    }
}

pub struct InMemoryRepository<T> {
    items: Vec<T>,
}

impl<T> InMemoryRepository<T> {
    pub fn new() -> InMemoryRepository<T> {
        InMemoryRepository { items: Vec::new() }
    }
}

impl<T> Default for InMemoryRepository<T> {
    fn default() -> Self {
        InMemoryRepository::new()
    }
}

impl<T: HasId> Repository<T> for InMemoryRepository<T> {
    fn add(&mut self, item: T) -> Result<(), T> {
        if self.contains(item.id()) {
            return Err(item);
        }
        self.items.push(item);
        Ok(())
    }

    fn get(&self, id: u32) -> Option<&T> {
        find_by_id(&self.items, id, |item| item.id())
    }

    fn get_mut(&mut self, id: u32) -> Option<&mut T> {
        self.items.iter_mut().find(|item| item.id() == id)
    }

    fn all(&self) -> &[T] {
        &self.items
    }
}

#[derive(Clone)]
pub struct IdCounter {
    next: Arc<Mutex<u32>>,
}

impl IdCounter {
    pub fn new(start: u32) -> IdCounter {
        IdCounter {
            next: Arc::new(Mutex::new(start)),
        }
    }

    pub fn next_id(&self) -> u32 {
        let mut guard = match self.next.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        let id = *guard;
        *guard += 1;
        id
    }
}
