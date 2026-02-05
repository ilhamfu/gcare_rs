mod get_employee_by_credential;
mod get_medical_checkup_by_id;
mod get_patient_by_code;

pub use get_employee_by_credential::handler as get_employee_by_credential;
pub use get_medical_checkup_by_id::handler as get_medical_checkup_by_id;
pub use get_patient_by_code::handler as get_patient_by_code;
