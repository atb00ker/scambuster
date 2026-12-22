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

/// Something the reporter saw. The order is the order in reports.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Observation {
    LooksLikeBank,
    AsksPassword,
    AsksCode,
    AsksCard,
    AsksIdentity,
    AsksApp,
    ThreatensBlock,
    PromisesReward,
}

impl Observation {
    pub fn label(self) -> &'static str {
        match self {
            Self::LooksLikeBank => "It used the bank's name, logo or design",
            Self::AsksPassword => "It asked for a net banking user name or password",
            Self::AsksCode => "It asked for an OTP, PIN or CVV",
            Self::AsksCard => "It asked for a card number",
            Self::AsksIdentity => "It asked for an Aadhaar number, PAN or KYC details",
            Self::AsksApp => "It asked to install an app",
            Self::ThreatensBlock => "It said that the account or card would be blocked",
            Self::PromisesReward => "It promised a reward, refund or points",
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
    /// The number, address or name the message showed as its sender.
    pub sender: Option<String>,
    pub observations: Vec<Observation>,
    /// What happened, as the reporter saw it.
    pub description: Option<String>,
    /// What the reporter thinks is going on.
    pub suspicion: Option<String>,
    /// Keep the values after `?` and `#` in the address.
    pub keep_link_details: bool,
    pub screenshot: Option<ScreenshotDraft>,
}
