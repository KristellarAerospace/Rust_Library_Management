
pub trait DisplayInfo {
    fn display_info(&self);
}

pub trait Validatable {
    fn validate(&self) -> Result<(), String>;
}

pub trait Calculable {
    fn calculate_fee(&self) -> f64;
}
