type LogFields = std::collections::BTreeMap<String, String>;

impl Runtime {
    // Reuse JSON's escaping and deterministic map order. Each record is
    // emitted through the ordinary Console path as one traceable line.
    fn log_line(&self, level: &str, message: String, fields: LogFields) {
        use JsonValue::{Case_Object as Object, Case_String as Text};
        let fields = fields.into_iter().map(|(k, v)| (k, Text(v))).collect();
        let record = Object(
            [
                ("level".into(), Text(level.into())),
                ("message".into(), Text(message)),
                ("fields".into(), Object(fields)),
            ]
            .into(),
        );
        self.output(
            self.json_stringify(&record)
                .unwrap_or_else(|error| fail(error)),
        );
    }

    fn log_info(&self, message: String, fields: LogFields) {
        self.log_line("info", message, fields)
    }

    fn log_warn(&self, message: String, fields: LogFields) {
        self.log_line("warn", message, fields)
    }

    fn log_error(&self, message: String, fields: LogFields) {
        self.log_line("error", message, fields)
    }
}
