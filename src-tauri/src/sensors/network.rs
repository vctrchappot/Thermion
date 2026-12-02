//! Throughput and address of the interface carrying the default route.

use std::net::{IpAddr, UdpSocket};
use std::time::{Duration, Instant};

use sysinfo::Networks;

use super::Network;

const ADDRESS_REFRESH: Duration = Duration::from_secs(10);

pub struct NetworkSource {
    networks: Option<Networks>,
    sampled_at: Instant,
    local_ip: Option<IpAddr>,
    resolved_at: Option<Instant>,
}

/// The source address the OS would use for outbound traffic. Connecting a UDP
/// socket only selects a route; no packet is sent. The target is a reserved
/// documentation address.
fn outbound_ip() -> Option<IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.0.2.1:9").ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_unspecified() && !ip.is_loopback()).then_some(ip)
}

impl NetworkSource {
    pub fn new() -> Self {
        Self {
            networks: Networks::new_with_refreshed_list().ok(),
            sampled_at: Instant::now(),
            local_ip: None,
            resolved_at: None,
        }
    }

    pub fn poll(&mut self) -> Network {
        let Some(networks) = &mut self.networks else {
            return Network::default();
        };
        let resolve = self
            .resolved_at
            .is_none_or(|at| at.elapsed() >= ADDRESS_REFRESH);
        if resolve {
            self.local_ip = outbound_ip();
            self.resolved_at = Some(Instant::now());
        }
        // Dropping vanished interfaces keeps the map from growing.
        networks.refresh(true);
        let seconds = self.sampled_at.elapsed().as_secs_f64();
        self.sampled_at = Instant::now();

        let active = self
            .local_ip
            .and_then(|ip| {
                networks
                    .iter()
                    .find(|(_, data)| data.ip_networks().iter().any(|n| n.addr == ip))
            })
            // Otherwise whichever interface is moving the most data.
            .or_else(|| {
                networks
                    .iter()
                    .filter(|(_, d)| d.received() + d.transmitted() > 0)
                    .max_by_key(|(_, d)| d.received() + d.transmitted())
            });

        let Some((name, data)) = active else {
            return Network::default();
        };
        let per_second = |bytes: u64| (seconds > 0.05).then(|| bytes as f64 / seconds);
        Network {
            interface: Some(name.to_string_lossy().into_owned()),
            local_ip: self.local_ip.map(|ip| ip.to_string()),
            down_bps: per_second(data.received()),
            up_bps: per_second(data.transmitted()),
        }
    }
}
