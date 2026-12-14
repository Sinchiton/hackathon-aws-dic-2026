#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum UploadMode {
    Off,
    Catalog,
    Open,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct UploadSettings {
    mode: UploadMode,
}

impl UploadSettings {
    pub(crate) fn from_env() -> Self {
        let mode = match std::env::var("VITALGRAPH_UPLOAD_MODE")
            .ok()
            .as_deref()
            .map(str::trim)
        {
            None | Some("catalog") => UploadMode::Catalog,
            Some("open") => UploadMode::Open,
            Some("off") | Some(_) => UploadMode::Off,
        };
        Self { mode }
    }

    pub(crate) fn mode(&self) -> &'static str {
        match self.mode {
            UploadMode::Off => "off",
            UploadMode::Catalog => "catalog",
            UploadMode::Open => "open",
        }
    }

    pub(crate) fn is_off(self) -> bool {
        self.mode == UploadMode::Off
    }

    pub(crate) fn is_catalog(self) -> bool {
        self.mode == UploadMode::Catalog
    }

    #[cfg(test)]
    pub(crate) fn for_test(mode: &str) -> Self {
        let mode = match mode {
            "off" => UploadMode::Off,
            "open" => UploadMode::Open,
            _ => UploadMode::Catalog,
        };
        Self { mode }
    }
}
