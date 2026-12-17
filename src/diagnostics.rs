#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault { Healthy, LocalLinkDown, HostUnreachable, ServiceDown, HandshakeFailed }
#[derive(Debug, PartialEq, Eq)]
pub struct Diagnosis {
    pub checks: Vec<&'static str>,
    pub cause: &'static str,
    pub recommendation: &'static str,
}
pub fn mock_diagnose(fault: Fault) -> Diagnosis {
    let (checks, cause, recommendation) = match fault {
        Fault::Healthy => (vec!["link up", "route available", "ICMP reply", "TCP connected", "health OK"], "Connection healthy", "No action required"),
        Fault::LocalLinkDown => (vec!["local link down"], "Local network link unavailable", "Check cable, adapter and switch port"),
        Fault::HostUnreachable => (vec!["link up", "route available", "ICMP timeout", "TCP timeout"], "Host unreachable; exact cause unknown", "Check power, IP, routing and remote cable"),
        Fault::ServiceDown => (vec!["link up", "ICMP reply", "TCP refused"], "Service endpoint unavailable", "Check service status, port and firewall"),
        Fault::HandshakeFailed => (vec!["link up", "TCP connected", "handshake failed"], "Application handshake failed", "Check protocol, credentials and service logs"),
    };
    Diagnosis { checks, cause, recommendation }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinguishes_host_and_service() {
        assert_ne!(mock_diagnose(Fault::HostUnreachable).cause, mock_diagnose(Fault::ServiceDown).cause);
        assert_eq!(mock_diagnose(Fault::LocalLinkDown).checks, vec!["local link down"]);
    }
}
