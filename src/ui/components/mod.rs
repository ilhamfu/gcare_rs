pub mod button;
pub mod detail_card;
pub mod icons;
pub mod input;
pub mod input_wrapper;
pub mod sidebar;
pub mod sidebar_link;
pub mod subsidebar_link;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Size {
    Lg,
    Md,
    Sm,
    Xs,
    Xxs,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    Primary,
    Secondary,
    Tertiary,
    Outline,
    Ghost,
    Text,
}

pub static CHECKMARK_ICON: &str = r###"<svg viewBox="0 0 20 20" fill="none" xmlns="http://www.w3.org/2000/svg"> <path d="M16.6663 5L7.49967 14.1667L3.33301 10" stroke="#05944F" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" /> </svg>"###;
//
