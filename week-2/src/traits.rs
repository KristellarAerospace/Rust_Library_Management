pub trait DisplayInfo {
    fn display_info(&self);
}

pub trait Validatable {
    fn validate(&self) -> Result<(), String>;
}

pub trait Calculable {
    fn calculate_fee(&self) -> f64;
}

pub fn find_by_id<T, F>(items: &[T], id: u32, get_id: F) -> Option<&T>
where
    F: Fn(&T) -> u32,
{
    items.iter().find(|item| get_id(item) == id)
}

pub fn find_by_id_mut<T, F>(items: &mut [T], id: u32, get_id: F) -> Option<&mut T>
where
    F: Fn(&T) -> u32,
{
    items.iter_mut().find(|item| get_id(item) == id)
}