use pnet::packet::icmp::{IcmpTypes, MutableIcmpPacket};
use pnet::packet::Packet;
use pnet::transport::{self, TransportChannelType};
use std::time::Duration;

pub async fn probe_icmp(
    dest: &str,
    ttl: u8,
) -> Result<Option<(String, f64)>, Box<dyn std::error::Error + Send + Sync>> {
    let (mut sender, mut receiver) = transport::transport_channel(
        64,
        TransportChannelType::Layer4(transport::TransportProtocol::Ipv4(IcmpTypes::EchoReply)),
    )?;

    let ip_dest: std::net::IpAddr = dns_lookup(dest).await?.parse().unwrap();
    let mut buf = [0u8; 64];
    {
        let mut icmp_packet = MutableIcmpPacket::new(&mut buf).unwrap();
        icmp_packet.set_icmp_type(IcmpTypes::EchoRequest);
        icmp_packet.set_payload(b"PING");
    }

    // Установка TTL
    sender.set_ttl(ttl as u32)?;

    let start = std::time::Instant::now();
    sender.send_to(icmp_packet, ip_dest).await?;

    let timeout = Duration::from_secs(2);
    if let Ok(Some(packet)) = receiver.recv_from(timeout).await {
        let rtt = start.elapsed().as_secs_f64() * 1000.0;
        let hop_ip = packet.get_source().to_string();
        return Ok(Some((hop_ip, rtt)));
    }

    Ok(None)
}

async fn dns_lookup(host: &str) -> Result<String, Box<dyn std::error::Error>> {
    use trust_dns_resolver::TokioAsyncResolver;
    let resolver = TokioAsyncResolver::tokio_from_system_conf()?;
    let response = resolver.lookup_ip(host).await?;
    Ok(response.iter().next().unwrap().to_string())
}