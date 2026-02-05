#[derive(Debug, sqlx::Type, Default)]
#[sqlx(type_name = "enum_education_recipient_relation")]
pub enum EducationRecipientRelation {
    #[default]
    #[sqlx(rename = "patient_only")]
    Only,
    #[sqlx(rename = "parent")]
    Parent,
    #[sqlx(rename = "child")]
    Child,
    #[sqlx(rename = "spouse")]
    Spouse,
    #[sqlx(rename = "other")]
    Other,
}

#[derive(Debug, sqlx::Type, Default)]
#[sqlx(type_name = "enum_education_method")]
pub enum EducationMethod {
    #[default]
    #[sqlx(rename = "verbal")]
    Verbal,
    #[sqlx(rename = "written")]
    Written,
    #[sqlx(rename = "demo")]
    Demo,
    #[sqlx(rename = "other")]
    Other,
}
impl std::fmt::Display for EducationMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            EducationMethod::Verbal => "verbal",
            EducationMethod::Written => "written",
            EducationMethod::Demo => "demo",
            EducationMethod::Other => "other",
        })
    }
}

#[derive(Debug, sqlx::Type, Default)]
#[sqlx(type_name = "enum_education_media")]
pub enum EducationMedia {
    #[default]
    #[sqlx(rename = "none")]
    None,
    #[sqlx(rename = "leaflet")]
    Leaflet,
    #[sqlx(rename = "audio_visual")]
    AudioVisual,
    #[sqlx(rename = "flip_sheet")]
    FlipSheet,
    #[sqlx(rename = "other")]
    Other,
}

impl std::fmt::Display for EducationMedia {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            EducationMedia::None => "none",
            EducationMedia::Leaflet => "leaflet",
            EducationMedia::AudioVisual => "audio_visual",
            EducationMedia::FlipSheet => "flip_sheet",
            EducationMedia::Other => "other",
        })
    }
}

#[derive(Debug, sqlx::Type, Default)]
#[sqlx(type_name = "enum_education_recipient_education")]
pub enum EducationRecipientEducation {
    #[default]
    #[sqlx(rename = "elementary")]
    Elementary,
    #[sqlx(rename = "junior_high")]
    JuniorHigh,
    #[sqlx(rename = "senior_high")]
    SeniorHigh,
    #[sqlx(rename = "diploma")]
    Diploma,
    #[sqlx(rename = "bachelor")]
    Bachelor,
    #[sqlx(rename = "master")]
    Master,
    #[sqlx(rename = "other")]
    Other,
}

#[derive(Debug, sqlx::Type, Default)]
#[sqlx(type_name = "enum_education_language")]
pub enum EducationRecipientLanguage {
    #[default]
    #[sqlx(rename = "only")]
    Only,
    #[sqlx(rename = "traditional")]
    Traditional,
    #[sqlx(rename = "foreign")]
    Foreign,
}

#[derive(Debug, sqlx::Type, Default)]
#[sqlx(type_name = "enum_education_recipient_living_place")]
pub enum EducationRecipientLivingPlace {
    #[default]
    #[sqlx(rename = "home")]
    Home,
    #[sqlx(rename = "parent")]
    Parent,
    #[sqlx(rename = "spouse")]
    Spouse,
    #[sqlx(rename = "offspring")]
    Offspring,
    #[sqlx(rename = "other")]
    Other,
}

#[derive(Debug, sqlx::Type, Default)]
#[sqlx(type_name = "enum_education_recipient_religion")]
pub enum EducationRecipientReligion {
    #[default]
    #[sqlx(rename = "islam")]
    Islam,
    #[sqlx(rename = "catholic")]
    Catholic,
    #[sqlx(rename = "christian")]
    Christian,
    #[sqlx(rename = "hindu")]
    Hindu,
    #[sqlx(rename = "budha")]
    Budha,
    #[sqlx(rename = "konghuchu")]
    Konghuchu,
    #[sqlx(rename = "other")]
    Other,
}
