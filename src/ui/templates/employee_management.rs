use maud::{Markup, Render};

use crate::ui::Postbody;

use super::dashboard_template::DashboardTemplate;

pub struct EmployeeManagementTemplate<'a> {
    template: DashboardTemplate<'a>,
    active: u8,
}

impl<'a> EmployeeManagementTemplate<'a> {
    pub fn new(template: DashboardTemplate<'a>, active: u8) -> Self {
        Self { template, active }
    }

    pub fn render(self, title: &'a str, body: impl Render, pre_end: impl Into<Postbody>) -> Markup {
        self.template.render(title, body, pre_end)
    }
}
