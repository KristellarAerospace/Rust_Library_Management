pub trait DisplayInfo {
    fn display_info(&self);
}

pub trait Validatable {
    fn validate(&self) -> Result<(), String>;
}

pub trait Calculable {
    fn calculate_fee(&self) -> f64;
}

pub fn print_all<T: DisplayInfo>(items: &[T]) {
    if items.is_empty() {
        println!("No records found.");
        return;
    }
    for item in items {
        item.display_info();
    }
    println!("Total: {}", items.len());
}

pub fn print_refs<T: DisplayInfo>(items: &[&T]) {
    if items.is_empty() {
        println!("No records found.");
        return;
    }
    for item in items {
        item.display_info();
    }
    println!("Total: {}", items.len());
}
