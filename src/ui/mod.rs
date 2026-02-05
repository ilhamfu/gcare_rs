use std::collections::HashMap;

use components::icons::{FEMALE_ICON, MALE_ICON};
use maud::{html, PreEscaped, Render};

use crate::dto::PersonSex;

pub mod components;
pub mod pages;
pub mod partials;
pub mod templates;

pub trait ExtraRender: Render {
    const RENDER_NAME: &'static str;
}

pub struct Postbody(HashMap<String, PreEscaped<String>>);
impl<T1> From<(T1,)> for Postbody
where
    T1: ExtraRender,
{
    fn from((t1,): (T1,)) -> Self {
        let mut map = HashMap::new();
        map.insert(T1::RENDER_NAME.to_string(), t1.render());
        Self(map)
    }
}
impl<T1, T2> From<(T1, T2)> for Postbody
where
    T1: ExtraRender,
    T2: ExtraRender,
{
    fn from((t1, t2): (T1, T2)) -> Self {
        let mut map = HashMap::new();
        map.insert(T1::RENDER_NAME.to_string(), t1.render());
        map.insert(T2::RENDER_NAME.to_string(), t2.render());
        Self(map)
    }
}

impl From<()> for Postbody {
    fn from(val: ()) -> Self {
        Self(Default::default())
    }
}

impl Render for Postbody {
    fn render(&self) -> maud::Markup {
        html!(
            @for (_,item) in self.0.iter(){
                (item)
            }
        )
    }
}

fn gender_to_icon(gender: &PersonSex) -> maud::Markup {
    let icon = match gender {
        PersonSex::Male => MALE_ICON,
        PersonSex::Female => FEMALE_ICON,
    };

    html! {
        (PreEscaped(icon))
    }
}
