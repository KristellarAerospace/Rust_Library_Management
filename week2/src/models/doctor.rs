
#[derive(Debug, Clone)]
pub struct Doctor {
    pub doctor_id: u32,
    pub name: String,
    pub specialization: String,
    pub consultation_fee: f64,
    pub availability: bool,
}

impl Doctor {
    pub fn new(
        doctor_id: u32,
        name: String,
        specialization: String,
        consultation_fee: f64,
    ) -> Self {
        Doctor {
            doctor_id,
            name,
            specialization,
            consultation_fee,
            availability: true,
        }
    }

    pub fn display(&self) {
        println!("-----------------------------");
        println!("Doctor ID       : {}", self.doctor_id);
        println!("Name            : {}", self.name);
        println!("Specialization  : {}", self.specialization);
        println!("Consultation Fee: {}", self.consultation_fee);

        if self.availability {
            println!("Availability    : Available");
        } else {
            println!("Availability    : Not Available");
        }
    }
}
