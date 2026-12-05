mod book;
mod errors;
mod inventory;
mod menu;

use inventory::Inventory;

fn main() {
    let mut inventory = Inventory::with_sample_data();
    menu::run(&mut inventory);
}
