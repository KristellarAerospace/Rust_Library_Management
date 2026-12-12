use std::collections::HashSet;
use std::thread;

use hospital_management::storage::{find_by_id, IdCounter};

struct Item {
    id: u32,
}

#[test]
fn generic_find_by_id_returns_some_or_none() {
    let items = vec![Item { id: 1 }, Item { id: 2 }];
    assert!(find_by_id(&items, 2, |item| item.id).is_some());
    assert!(find_by_id(&items, 5, |item| item.id).is_none());
}

#[test]
fn shared_counter_gives_unique_ids_across_threads() {
    let counter = IdCounter::new(1);
    let mut handles = Vec::new();
    for _ in 0..4 {
        let handle_counter = counter.clone();
        handles.push(thread::spawn(move || {
            (0..25).map(|_| handle_counter.next_id()).collect::<Vec<u32>>()
        }));
    }
    let mut seen = HashSet::new();
    for handle in handles {
        for id in handle.join().unwrap() {
            seen.insert(id);
        }
    }
    assert_eq!(seen.len(), 100);
}
