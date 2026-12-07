use std::path::Path;

use super::Writing;

pub(super) fn install(folder: &Path, active: bool) {
    let program = folder.join("fake");
    std::fs::write(&program, "").expect("a program");
    let description =
        r#"{"contract":1,"id":"fake","name":"Fake","capabilities":["words","learn"]}"#;
    std::fs::write(folder.join("fake.plugin.json"), description).expect("its description");
    let kept = serde_json::json!({ "binary": program, "active": active });
    let layout = serde_json::json!({ "plugins": { "fake": kept } });
    std::fs::write(folder.join("layout.json"), layout.to_string()).expect("a layout");
}

impl Writing<'_> {
    pub fn listening(&self) -> bool {
        let composer = &self.composer;
        self.cx
            .read(|cx| composer.read(cx).words.read(cx).is_listening())
    }

    pub fn switch_off(&mut self) {
        let session = self.session.clone();
        self.cx.update(|_, cx| {
            session.update(cx, |session, cx| {
                for plugin in session.layout_mut().prefs.plugins.values_mut() {
                    plugin.active = false;
                }
                session.reconcile_plugins(cx);
            });
        });
        self.cx.run_until_parked();
    }
}
