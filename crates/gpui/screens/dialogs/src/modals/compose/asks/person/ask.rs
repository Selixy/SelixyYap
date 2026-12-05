use gpui::{App, Context, Entity, ParentElement, Window};
use selixyyap_core::{
    application::{Action, Application, PersonAsk, PersonDialog, person_prompt},
    i18n::tr,
};
use selixyyap_gpui_kit::{ButtonKind, TextInput};
use selixyyap_gpui_session::Session;

use crate::common::{
    Answer, Check, Dialog, FieldShape, Host, Sheet, clicked, closing, confirming, field, labeled,
    problem,
};

pub(crate) struct PersonAsked {
    text: Entity<TextInput>,
    filled: bool,
}

fn asked(session: &Entity<Session>, cx: &App) -> Option<PersonDialog> {
    session.read(cx).app().state.person_dialog.clone()
}

impl Dialog for PersonAsked {
    type Key = (String, PersonAsk);

    fn key(app: &Application) -> Option<Self::Key> {
        app.state
            .person_dialog
            .as_ref()
            .filter(|dialog| !matches!(dialog.ask, PersonAsk::Unfriend | PersonAsk::Call))
            .map(|dialog| (dialog.user.clone(), dialog.ask))
    }

    fn open(session: &Entity<Session>, _: &mut Window, cx: &mut Context<'_, Host<Self>>) -> Self {
        let shown = asked(session, cx);
        let initial = shown
            .as_ref()
            .and_then(|dialog| dialog.text.clone())
            .unwrap_or_default();
        let placeholder = shown.map_or("", |dialog| {
            person_prompt(&session.read(cx).app().state, &dialog).field
        });
        let text = field(
            (placeholder, FieldShape::Line),
            &initial,
            |_: &mut PersonAsked, _: String| None,
            cx,
        );
        Self {
            text,
            filled: false,
        }
    }

    fn input(&self) -> Option<Entity<TextInput>> {
        Some(self.text.clone())
    }

    fn answer(&mut self, answer: Answer, app: &Application, cx: &App) -> Option<Action> {
        let dialog = app.state.person_dialog.as_ref()?;
        match answer {
            Answer::Dismiss => Some(Action::ClosePersonDialog),
            Answer::Submit => Some(Action::AnswerPerson(self.text.read(cx).text().to_owned())),
            Answer::Step(step) => {
                let count = person_prompt(&app.state, dialog).options.len();
                let last = count.checked_sub(1)?;
                let next = (dialog.choice as isize + step).clamp(0, last as isize);
                Some(Action::ChoosePersonOption(next as usize))
            }
        }
    }

    fn view(
        &mut self,
        session: &Entity<Session>,
        _: &mut Window,
        cx: &mut Context<'_, Host<Self>>,
    ) -> Sheet {
        let Some(dialog) = asked(session, cx) else {
            return Sheet::new("person-ask");
        };
        if !self.filled
            && let Some(text) = dialog.text.clone()
        {
            self.text.update(cx, |input, cx| input.set_text(&text, cx));
            self.filled = true;
        }
        let prompt = person_prompt(&session.read(cx).app().state, &dialog);
        let kind = if prompt.danger {
            ButtonKind::Danger
        } else {
            ButtonKind::Primary
        };
        let loading = dialog.text.is_none();
        let mut sheet = Sheet::new("person-ask").title(prompt.title);
        if !prompt.text.is_empty() {
            sheet = sheet.subtitle(prompt.text);
        }
        for (index, option) in prompt.options.into_iter().enumerate() {
            let check = Check::new(("person-option", index), option, index == dialog.choice)
                .on_click(clicked(
                    move |_: &mut PersonAsked| Some(Action::ChoosePersonOption(index)),
                    cx,
                ));
            sheet = sheet.child(check);
        }
        if !prompt.field.is_empty() {
            sheet = sheet.child(labeled(prompt.field, self.text.clone()));
        }
        sheet = sheet.children(dialog.error.clone().map(|error| problem(error, cx)));
        sheet
            .footer(closing(tr("common.cancel"), cx))
            .footer(confirming(
                prompt.confirm,
                kind,
                !loading && !dialog.saving,
                cx,
            ))
    }
}
