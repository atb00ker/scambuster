use jiff::Timestamp;

/// How the link reached the person.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Arrival {
    Sms,
    WhatsApp,
    Email,
    PhoneCall,
    SocialMedia,
    SearchResult,
    Other,
}

impl Arrival {
    pub fn label(self) -> &'static str {
        match self {
            Self::Sms => "SMS",
            Self::WhatsApp => "WhatsApp",
            Self::Email => "Email",
            Self::PhoneCall => "Phone call",
            Self::SocialMedia => "Social media",
            Self::SearchResult => "Search result or advertisement",
            Self::Other => "Another way",
        }
    }
}

/// A rectangle to paint over, in pixels of the picture as it is displayed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HiddenArea {
    pub left: u32,
    pub top: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScreenshotDraft {
    pub bytes: Vec<u8>,
    pub hidden_areas: Vec<HiddenArea>,
}

/// What a reporter filled in, before any check.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Draft {
    pub link: String,
    pub bank: String,
    pub received_at: Timestamp,
    pub arrival: Arrival,
    /// Anything else the reporter wants to say.
    pub note: Option<String>,
    pub screenshot: Option<ScreenshotDraft>,
}
