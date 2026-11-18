use gpui::SharedString;
use hbs_project::connection::{ConnectionStatus, ConnectionViewSnapshot};
use hbs_ui::icons::Icon;

/// Prepared on model notification, never while painting the status strip.
#[derive(Clone, Debug)]
pub struct ConnectionPresentation {
    pub icon: Icon,
    pub summary: SharedString,
    pub details: SharedString,
    pub connect_label: SharedString,
    pub connect_enabled: bool,
    pub disconnect_enabled: bool,
    pub rejection: Option<SharedString>,
}

impl ConnectionPresentation {
    pub(crate) fn new(snapshot: &ConnectionViewSnapshot, rejection: Option<&str>) -> Self {
        let text = snapshot.text();
        let mut summary = format!("hilbench {}", text.status);
        if let Some(surrogate) = text.surrogate {
            summary.push_str(" · ");
            summary.push_str(&surrogate);
        }
        summary.push_str(" · ");
        summary.push_str(snapshot.integration_notice);
        if snapshot.applies_on_reconnect {
            summary.push_str(" · 다시 연결하면 적용");
        }
        if let Some(reason) = rejection {
            summary.push_str(" · 요청 거절: ");
            summary.push_str(reason);
        }
        let mut details = vec![summary.clone()];
        details.extend(text.details);
        let connect_enabled = snapshot.connect_unavailable.is_none();
        let reconnect = matches!(
            snapshot.status,
            ConnectionStatus::Connected | ConnectionStatus::Disconnected(_)
        ) || snapshot.executable.is_some();
        let action = if reconnect { "다시 연결" } else { "연결" };
        Self {
            icon: match snapshot.status {
                ConnectionStatus::Unavailable(_) | ConnectionStatus::Disconnected(_) => {
                    Icon::Warning
                }
                ConnectionStatus::NotConnected => Icon::Minus,
                ConnectionStatus::Connecting
                | ConnectionStatus::Connected
                | ConnectionStatus::Disconnecting => Icon::Info,
            },
            summary: summary.into(),
            details: details.join("\n").into(),
            connect_label: action.into(),
            connect_enabled,
            disconnect_enabled: matches!(snapshot.status, ConnectionStatus::Connected),
            rejection: rejection.map(|reason| reason.to_owned().into()),
        }
    }
}
