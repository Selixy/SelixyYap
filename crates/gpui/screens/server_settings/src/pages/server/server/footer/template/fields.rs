use selixyyap_core::{
    application::{Action, SettingsText, TemplatePage},
    i18n::tr,
};
use selixyyap_gpui_kit::metrics;

use crate::common::Want;

pub(super) const TITLE: &str = "template-title";
pub(super) const ABOUT: &str = "template-about";

pub(crate) fn template_fields(page: &TemplatePage) -> Vec<Want> {
    let title = Want::new(TITLE, page.name.clone(), |screen, _, text, cx| {
        let field = SettingsText::Name;
        screen.dispatch(Action::WriteServerSetting { field, text }, cx);
    })
    .hint(tr("server_settings.template.name_hint"))
    .focused();
    let mut about = Want::new(ABOUT, page.description.clone(), |screen, _, text, cx| {
        let field = SettingsText::Description;
        screen.dispatch(Action::WriteServerSetting { field, text }, cx);
    })
    .hint(tr("server_settings.template.about_hint"));
    about.area = Some(metrics::TEMPLATE_AREA_HEIGHT);
    vec![title, about]
}
