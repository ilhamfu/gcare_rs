mod education_template;
mod employee;
// mod initial_study;
mod login;
mod medical_checkup;
mod new_user;
mod register;

pub use education_template::*;
pub use employee::*;
// pub use initial_study::*;
pub use login::*;
pub use medical_checkup::*;
pub use new_user::*;
pub use register::*;

pub const EDUCATION_MEDIA_LIST: [(&str, &str); 5] = [
    ("none", "Tidak Ada"),
    ("leaflet", "Leaflet"),
    ("flip_sheet", "Lembar Balik"),
    ("audio_visual", "Audio/Visual"),
    ("other", "Lainnya"),
];

pub const REQIUREMENT_LIST: [&str; 11] = [
    "Asuhan Medis",
    "Asuhan Gizi",
    "Asuhan Keperawatan",
    "Hand Hygiene",
    "Pendaftaran dan Admisi",
    "Rohani",
    "Pengobatan",
    "Rehabilitasi",
    "Prosedure & Perawatan",
    "Manajemen Nyeri",
    "Penggunaan Alat Medis",
];
pub const DIFFICULTY_LIST: [&str; 15] = [
    "Gangguan Pedengaran",
    "Gangguan Penglihatan",
    "Gangguan Bicara",
    "Gangguan Emosi",
    "Gangguan Fisik & Kognitif",
    "Motivasi Buruk/Kurang",
    "Memory Hilang",
    "Fisik Lemah",
    "Alkoholik",
    "Perokok Aktif",
    "Perokok Pasif",
    "Bahasa",
    "Takut",
    "Tidak Tertarik",
    "Tidak Nyaman",
];
