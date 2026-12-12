use crate::errors::HospitalError;

pub trait DisplayInfo {
    fn display_info(&self);
}

pub trait Validatable {
    fn validate(&self) -> Result<(), HospitalError>;
}

pub trait Calculable {
    fn calculate_fee(&self) -> f64;
}
