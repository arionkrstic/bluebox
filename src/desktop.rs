//! Local desktop presentation facts. This build has no guest manager, message
//! provider, agent grant store, or display transport; a host probe grants none.
use crate::{MESSAGING_STATUS, STATUS};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    Display,
    #[default]
    Info,
    Settings,
    Agents,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Capability {
    Display,
    RuntimeManagement,
    Messaging,
    Calls,
    AgentAccess,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub code: &'static str,
    pub reason: &'static str,
}

#[derive(Debug)]
pub struct Desktop {
    tab: Tab,
    // Launch-time snapshot: openability only, never an activation or health signal.
    kvm: &'static str,
}

impl Default for Desktop {
    fn default() -> Self {
        Self::with_kvm("unknown")
    }
}

impl Desktop {
    pub fn from_host() -> Self {
        Self::with_kvm(crate::host::kvm())
    }

    pub fn with_kvm(kvm: &'static str) -> Self {
        let kvm = match kvm {
            "accessible" | "missing" | "denied" | "unsupported" => kvm,
            _ => "unknown",
        };
        Self {
            tab: Tab::Info,
            kvm,
        }
    }

    pub fn select(&mut self, tab: Tab) {
        self.tab = tab;
    }

    pub fn tab(&self) -> Tab {
        self.tab
    }

    pub fn kvm(&self) -> &'static str {
        self.kvm
    }

    pub fn service_status(&self) -> &'static str {
        STATUS
    }

    pub fn messaging_status(&self) -> &'static str {
        MESSAGING_STATUS
    }

    /// Describes why an unsupported operation is not exposed. No command dispatch,
    /// permission mutation, synthetic success or external probing lives behind it.
    pub const fn refusal(cap: Capability) -> Refusal {
        let (code, reason) = match cap {
            Capability::Display => (
                "no_display_transport",
                "No native guest display is attached.",
            ),
            Capability::RuntimeManagement => (
                "platform_not_authorized",
                "This build has no authorized guest setup or management route.",
            ),
            Capability::Messaging => ("no_message_provider", "No messaging provider is connected."),
            Capability::Calls => ("no_call_provider", "No call provider is available."),
            Capability::AgentAccess => ("no_grant_backend", "No agent is linked or authorized."),
        };
        Refusal { code, reason }
    }
}
