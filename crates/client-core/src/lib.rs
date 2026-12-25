use std::num::NonZeroU16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Protocol {
    Rdp,
    Vnc,
    AppleScreenSharing,
}

impl Protocol {
    pub const ALL: [Self; 3] = [Self::Rdp, Self::Vnc, Self::AppleScreenSharing];

    pub fn label(self) -> &'static str {
        match self {
            Self::Rdp => "RDP",
            Self::Vnc => "VNC",
            Self::AppleScreenSharing => "Apple Screen Sharing (ARD)",
        }
    }

    pub fn default_port(self) -> NonZeroU16 {
        NonZeroU16::new(match self {
            Self::Rdp => 3389,
            Self::Vnc | Self::AppleScreenSharing => 5900,
        })
        .expect("protocol ports are nonzero")
    }
}

/// Reference to an OS credential store entry. No password is stored here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CredentialId(pub String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SshProfileId(pub String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SshProfile {
    pub id: SshProfileId,
    pub name: String,
    pub host: String,
    pub port: NonZeroU16,
    pub username: String,
    pub credential: Option<CredentialId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Route {
    Direct,
    Ssh(SshProfileId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Connection {
    pub name: String,
    pub host: String,
    pub protocol: Protocol,
    pub port: NonZeroU16,
    pub username: String,
    pub credential: Option<CredentialId>,
    pub route: Route,
}

impl Connection {
    pub fn new(name: &str, host: &str, protocol: Protocol, port: u16) -> Result<Self, &'static str> {
        let name = name.trim();
        let host = host.trim();
        if name.is_empty() {
            return Err("Введите имя подключения.");
        }
        if host.is_empty() || host.contains(char::is_whitespace) || host.contains('/') {
            return Err("Введите имя хоста или IP-адрес.");
        }
        let port = NonZeroU16::new(port).ok_or("Порт должен быть от 1 до 65535.")?;
        Ok(Self {
            name: name.into(),
            host: host.into(),
            protocol,
            port,
            username: String::new(),
            credential: None,
            route: Route::Direct,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputMode {
    Direct,
    Trackpad,
    Pan,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayMode {
    Fit,
    ActualSize,
}

/// Fit the remote framebuffer into a viewport while preserving aspect ratio.
pub fn fit_scale(frame: (u32, u32), viewport: (u32, u32)) -> Option<f64> {
    let (width, height) = frame;
    let (view_width, view_height) = viewport;
    if width == 0 || height == 0 || view_width == 0 || view_height == 0 {
        return None;
    }
    Some((f64::from(view_width) / f64::from(width)).min(f64::from(view_height) / f64::from(height)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retina_frame_fits_without_cropping() {
        let scale = fit_scale((4112, 2658), (1042, 674)).unwrap();
        assert!((4112.0 * scale - 1042.0).abs() < 0.0001);
        assert!(2658.0 * scale <= 674.0);
        assert_eq!(fit_scale((0, 2658), (1042, 674)), None);
    }

    #[test]
    fn apple_profile_uses_vnc_port_and_direct_route() {
        let protocol = Protocol::AppleScreenSharing;
        let connection = Connection::new("Mac", "mac.example.org", protocol, protocol.default_port().get()).unwrap();
        assert_eq!(connection.port.get(), 5900);
        assert_eq!(connection.route, Route::Direct);
        assert!(Connection::new("Mac", "mac.example.org", protocol, 0).is_err());
    }
}
