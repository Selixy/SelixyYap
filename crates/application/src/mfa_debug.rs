use super::MfaPrompt;

impl std::fmt::Debug for MfaPrompt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MfaPrompt")
            .field("id", &self.id)
            .field("methods", &self.methods)
            .field("method", &self.method)
            .field("phone", &self.phone)
            .field("busy", &self.busy)
            .field("error", &self.error)
            .field("warned", &self.warned)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_typed_code_stays_out_of_debug() {
        let prompt = super::MfaPrompt {
            id: 1,
            methods: Vec::new(),
            method: None,
            code: "123456".into(),
            phone: None,
            busy: false,
            error: None,
            warned: false,
        };
        assert!(!format!("{prompt:?}").contains("123456"));
    }
}
