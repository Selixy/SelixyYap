use gpui::{AnyElement, Context, ElementId, IntoElement, ParentElement};
use selixyyap_core::{
    application::{Action, MfaPrompt},
    chat::MfaMethod,
    i18n::tr,
};
use selixyyap_dialogs::{mfa_countdown, mfa_method_label, mfa_words};
use selixyyap_gpui_kit::{Button, ButtonKind, ListItem};

use super::{Mfa, secret::hidden};
use crate::common::{
    Host, Sheet, clicked, closing, confirming, heading, note, problem, sending, stack,
};

fn methods(choices: &[MfaMethod], cx: &Context<'_, Host<Mfa>>) -> AnyElement {
    let rows = choices.iter().enumerate().map(|(index, &method)| {
        ListItem::new(ElementId::from(("mfa-method", index)))
            .label(mfa_method_label(method))
            .on_click(clicked(move |_| Some(Action::ChooseMfa(Some(method))), cx))
    });
    stack()
        .child(note(tr("mfa.choose_how_to_confirm_it_s_you"), cx))
        .children(rows)
        .into_any_element()
}

fn warning(left: u32, others: bool, cx: &Context<'_, Host<Mfa>>) -> AnyElement {
    let sure = Button::new("mfa-backup", tr("mfa.i_m_sure_use_a_backup_code"))
        .disabled(left > 0)
        .on_click(clicked(|_: &mut Mfa| Some(Action::ConfirmMfa), cx));
    stack()
        .child(heading(tr("mfa.slow_down_are_you_sure"), cx))
        .child(note(tr("mfa.backup_codes_can_only_be_used_one_time_e"), cx))
        .children(others.then(|| note(tr("mfa.if_you_have_access_to_any_of_your_other"), cx)))
        .child(note(mfa_countdown(left), cx))
        .child(sure)
        .into_any_element()
}

fn asking(shown: &Mfa, prompt: &MfaPrompt, cx: &Context<'_, Host<Mfa>>) -> AnyElement {
    let (words, placeholder) = mfa_words(prompt);
    let input = (!placeholder.is_empty()).then(|| {
        if prompt.method == Some(MfaMethod::Password) {
            hidden(&shown.input, prompt.code.chars().count(), cx).into_any_element()
        } else {
            shown.input.clone().into_any_element()
        }
    });
    stack()
        .child(note(words, cx))
        .children(input)
        .into_any_element()
}

fn footed(mut modal: Sheet, prompt: &MfaPrompt, cx: &Context<'_, Host<Mfa>>) -> Sheet {
    let listing = prompt.method.is_none() && prompt.usable().next().is_some();
    if !listing && prompt.usable().count() > 1 {
        let label = tr("mfa.verify_with_something_else");
        modal = modal.footer(sending("mfa-else", label, || Action::ChooseMfa(None), cx));
    }
    if !listing && prompt.method == Some(MfaMethod::Sms) && prompt.phone.is_some() {
        let label = tr("mfa.resend_code");
        modal = modal.footer(sending("mfa-resend", label, || Action::ResendMfa, cx));
    }
    let asks = !listing && !prompt.warning() && !mfa_words(prompt).1.is_empty();
    modal = modal.footer(closing(tr("common.cancel"), cx));
    if !asks {
        return modal;
    }
    let label = if prompt.busy {
        tr("mfa.confirming")
    } else {
        tr("mfa.confirm")
    };
    modal.footer(confirming(label, ButtonKind::Primary, prompt.ready(), cx))
}

pub(super) fn body(shown: &Mfa, prompt: &MfaPrompt, cx: &Context<'_, Host<Mfa>>) -> Sheet {
    let choices: Vec<MfaMethod> = prompt.usable().collect();
    let part = if prompt.method.is_none() && !choices.is_empty() {
        methods(&choices, cx)
    } else if prompt.warning() {
        warning(shown.left, choices.len() > 1, cx)
    } else {
        asking(shown, prompt, cx)
    };
    let modal = Sheet::new("mfa")
        .title(tr("mfa.multi_factor_authentication"))
        .child(part)
        .children(prompt.error.clone().map(|error| problem(error, cx)));
    footed(modal, prompt, cx)
}
