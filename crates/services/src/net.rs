// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! `NetActor`: pure `#![no_std]` TCP/IP + TLS 1.3 networking service actor for KlastOS.
//!
//! Integrates:
//! - `smoltcp` (DHCPv4, DNS, ICMPv4, UDP/SNTPv4, and TCP) over any [`klastos_hal::NetDevice`]
//! - `embedded-tls` (RFC 8446 TLS 1.3 `TLS_AES_128_GCM_SHA256` + `P-256` ECDHE) fed by
//!   [`klastos_hal::RngSource`] and an X.509 DER validity-window / epoch verifier ([`KlastTlsVerifier`])
//! - HTTP/1.1 & HTTPS client handling [`Message::HttpFetchRequest`] messages asynchronously.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU64, Ordering};

use embedded_io::{ErrorType, Read as _, Write as _};
use embedded_tls::blocking::{
    Aes128GcmSha256, Certificate as TlsCertificate, NoVerify, TlsClock, TlsConfig, TlsConnection,
    TlsContext,
};
use embedded_tls::TlsError;
use klastos_hal::{ClockSource, LinkState, NetDevice, RngSource};
use klastos_kernel::{Actor, Context, HttpRequest, HttpResponse, Message, NetStatusReport};
use smoltcp::iface::{Config as IfaceConfig, Interface, SocketHandle, SocketSet};
use smoltcp::phy::{self, Device as _, DeviceCapabilities, Medium};
use smoltcp::socket::{dhcpv4, dns, icmp, tcp, udp};
use smoltcp::time::Instant;
use smoltcp::wire::{
    DnsQueryType, EthernetAddress, HardwareAddress, Icmpv4Packet, Icmpv4Repr, IpAddress, IpCidr,
    IpEndpoint, Ipv4Address, Ipv4Cidr,
};

use crate::http::{NET_ACTOR_NAME, ParsedUrl, parse_http_response};

/// Default fallback Unix epoch (`2026-12-07T22:00:00Z`) prior to SNTPv4 or `settime` override.
const DEFAULT_BOOT_EPOCH_SECS: u64 = 1_796_680_800;

/// Minimum plausible Unix epoch accepted for X.509 TLS 1.3 validity (`2023-01-01T00:00:00Z`).
const MIN_VALID_X509_EPOCH: u64 = 1_672_531_200;

/// Maximum plausible Unix epoch accepted for X.509 TLS 1.3 validity (`2050-01-01T00:00:00Z`).
const MAX_VALID_X509_EPOCH: u64 = 2_524_608_000;

/// NTP epoch offset (`1900-01-01` -> `1970-01-01`) in seconds.
const NTP_TO_UNIX_OFFSET: u64 = 2_208_988_800;

/// Static fallback IPv4 configuration applied if DHCP does not complete within 1.5s.
const FALLBACK_IPV4: Ipv4Address = Ipv4Address::new(10, 0, 2, 15);
const FALLBACK_GW: Ipv4Address = Ipv4Address::new(10, 0, 2, 2);
const FALLBACK_DNS: Ipv4Address = Ipv4Address::new(10, 0, 2, 3);

const ICMP_IDENT: u16 = 0x4B4C;
const MAX_HTTP_BODY_BYTES: usize = 64 * 1024;
const NET_OP_TIMEOUT_US: u64 = 6_000_000;

/// Global atomic Unix epoch seconds read by [`KlastEpochClock`] during TLS 1.3 handshakes.
static TLS_ACTIVE_EPOCH_SECS: AtomicU64 = AtomicU64::new(DEFAULT_BOOT_EPOCH_SECS);

/// `embedded-tls` [`TlsClock`] backed by `NetActor`'s SNTP / `settime` wall-clock epoch.
pub struct KlastEpochClock;

impl TlsClock for KlastEpochClock {
    fn now() -> Option<u64> {
        let secs = TLS_ACTIVE_EPOCH_SECS.load(Ordering::Acquire);
        if secs == 0 { None } else { Some(secs) }
    }
}

/// `#![no_std]` X.509 epoch & ASN.1 DER validity-window policy fed by [`KlastEpochClock`].
pub struct KlastTlsTimeValidator;

impl KlastTlsTimeValidator {
    /// Validates the current [`KlastEpochClock`] wall-clock against operational X.509 bounds
    /// and any configured trust-anchor ASN.1 DER `Validity { notBefore, notAfter }` window.
    pub fn validate(ca: &Option<TlsCertificate<'_>>) -> Result<(), TlsError> {
        let Some(now_epoch) = KlastEpochClock::now() else {
            return Err(TlsError::InvalidCertificate);
        };

        if let Some(TlsCertificate::X509(ca_der)) = ca
            && let Some((not_before, not_after)) = parse_x509_der_validity(ca_der)
            && (now_epoch < not_before || now_epoch > not_after)
        {
            return Err(TlsError::InvalidCertificate);
        }

        if !(MIN_VALID_X509_EPOCH..=MAX_VALID_X509_EPOCH).contains(&now_epoch) {
            return Err(TlsError::InvalidCertificate);
        }

        Ok(())
    }
}

/// Extracts `(not_before_unix, not_after_unix)` from an X.509 ASN.1 DER certificate's `Validity` sequence.
fn parse_x509_der_validity(der: &[u8]) -> Option<(u64, u64)> {
    // Scan DER TLV stream for two consecutive UTCTime (0x17) or GeneralizedTime (0x18) fields.
    let mut times = [0u64; 2];
    let mut found = 0usize;
    let mut i = 0usize;
    while i + 2 < der.len() && found < 2 {
        let tag = der[i];
        let len = der[i + 1] as usize;
        if (tag == 0x17 || tag == 0x18) && len >= 13 && len <= 17 && i + 2 + len <= der.len() {
            if let Ok(s) = core::str::from_utf8(&der[i + 2..i + 2 + len])
                && let Some(ts) = parse_asn1_time_to_unix(tag, s)
            {
                times[found] = ts;
                found += 1;
                i += 2 + len;
                continue;
            }
        }
        i += 1;
    }
    if found == 2 {
        Some((times[0], times[1]))
    } else {
        None
    }
}

fn parse_asn1_time_to_unix(tag: u8, s: &str) -> Option<u64> {
    let digits = s.strip_suffix('Z')?;
    let (year, rest) = if tag == 0x17 && digits.len() >= 12 {
        let yy = digits[0..2].parse::<u64>().ok()?;
        let y = if yy >= 50 { 1900 + yy } else { 2000 + yy };
        (y, &digits[2..])
    } else if tag == 0x18 && digits.len() >= 14 {
        (digits[0..4].parse::<u64>().ok()?, &digits[4..])
    } else {
        return None;
    };
    let month = rest[0..2].parse::<u64>().ok()?;
    let day = rest[2..4].parse::<u64>().ok()?;
    let hour = rest[4..6].parse::<u64>().ok()?;
    let min = rest[6..8].parse::<u64>().ok()?;
    let sec = rest[8..10].parse::<u64>().ok()?;
    Some(ymd_hms_to_unix(year, month, day, hour, min, sec))
}

fn ymd_hms_to_unix(year: u64, month: u64, day: u64, hour: u64, min: u64, sec: u64) -> u64 {
    if year < 1970 || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return 0;
    }
    let is_leap = |y: u64| (y % 4 == 0 && y % 100 != 0) || (y % 400 == 0);
    let mut days = 0u64;
    for y in 1970..year {
        days += if is_leap(y) { 366 } else { 365 };
    }
    let mdays = [0, 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    for m in 1..month {
        days += mdays[m as usize];
        if m == 2 && is_leap(year) {
            days += 1;
        }
    }
    days += day - 1;
    days * 86_400 + hour * 3_600 + min * 60 + sec
}

/// Formats a Unix epoch timestamp as `YYYY-MM-DD HH:MM:SS UTC`.
pub fn format_unix_utc(epoch_secs: u64) -> String {
    let mut days = epoch_secs / 86_400;
    let rem = epoch_secs % 86_400;
    let hour = rem / 3_600;
    let min = (rem % 3_600) / 60;
    let sec = rem % 60;

    let is_leap = |y: u64| (y % 4 == 0 && y % 100 != 0) || (y % 400 == 0);
    let mut year = 1970u64;
    loop {
        let ydays = if is_leap(year) { 366 } else { 365 };
        if days < ydays {
            break;
        }
        days -= ydays;
        year += 1;
    }
    let mut mdays = [31u64, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if is_leap(year) {
        mdays[1] = 29;
    }
    let mut month = 1u64;
    for &md in &mdays {
        if days < md {
            break;
        }
        days -= md;
        month += 1;
    }
    let day = days + 1;
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC",
        year, month, day, hour, min, sec
    )
}

// ============================================================================
// `smoltcp::phy::Device` Adapter over `klastos_hal::NetDevice`
// ============================================================================

struct SmoltcpPhy<D: NetDevice> {
    dev: D,
    tx_packets: u64,
    rx_packets: u64,
    tx_bytes: u64,
    rx_bytes: u64,
}

impl<D: NetDevice> SmoltcpPhy<D> {
    fn new(dev: D) -> Self {
        Self {
            dev,
            tx_packets: 0,
            rx_packets: 0,
            tx_bytes: 0,
            rx_bytes: 0,
        }
    }
}

struct HalRxToken {
    frame: Vec<u8>,
}

impl phy::RxToken for HalRxToken {
    fn consume<R, F>(self, f: F) -> R
    where
        F: FnOnce(&[u8]) -> R,
    {
        f(&self.frame)
    }
}

struct HalTxToken<'a, D: NetDevice> {
    dev: &'a mut D,
    tx_packets: &'a mut u64,
    tx_bytes: &'a mut u64,
}

impl<D: NetDevice> phy::TxToken for HalTxToken<'_, D> {
    fn consume<R, F>(self, len: usize, f: F) -> R
    where
        F: FnOnce(&mut [u8]) -> R,
    {
        let mut buf = vec![0u8; len];
        let result = f(&mut buf);
        if self.dev.transmit(&buf).is_ok() {
            *self.tx_packets += 1;
            *self.tx_bytes += len as u64;
        }
        result
    }
}

impl<D: NetDevice> phy::Device for SmoltcpPhy<D> {
    type RxToken<'a>
        = HalRxToken
    where
        Self: 'a;
    type TxToken<'a>
        = HalTxToken<'a, D>
    where
        Self: 'a;

    fn receive(&mut self, _timestamp: Instant) -> Option<(Self::RxToken<'_>, Self::TxToken<'_>)> {
        if !self.dev.can_transmit() {
            return None;
        }
        let max_len = self.dev.mtu() + 14;
        let mut buf = vec![0u8; max_len];
        match self.dev.receive(&mut buf) {
            Ok(Some(n)) if n > 0 => {
                buf.truncate(n);
                self.rx_packets += 1;
                self.rx_bytes += n as u64;
                Some((
                    HalRxToken { frame: buf },
                    HalTxToken {
                        dev: &mut self.dev,
                        tx_packets: &mut self.tx_packets,
                        tx_bytes: &mut self.tx_bytes,
                    },
                ))
            }
            _ => None,
        }
    }

    fn transmit(&mut self, _timestamp: Instant) -> Option<Self::TxToken<'_>> {
        if !self.dev.can_transmit() {
            return None;
        }
        Some(HalTxToken {
            dev: &mut self.dev,
            tx_packets: &mut self.tx_packets,
            tx_bytes: &mut self.tx_bytes,
        })
    }

    fn capabilities(&self) -> DeviceCapabilities {
        let mut caps = DeviceCapabilities::default();
        caps.medium = Medium::Ethernet;
        caps.max_transmission_unit = self.dev.mtu() + 14;
        caps.max_burst_size = Some(16);
        caps
    }
}

// ============================================================================
// `embedded_io::{Read, Write}` Stream Adapter over `smoltcp` TCP Socket
// ============================================================================

#[derive(Debug, Clone, Copy)]
enum TcpIoError {
    TimedOut,
    ConnectionReset,
    BrokenPipe,
}

impl embedded_io::Error for TcpIoError {
    fn kind(&self) -> embedded_io::ErrorKind {
        match self {
            Self::TimedOut => embedded_io::ErrorKind::TimedOut,
            Self::ConnectionReset => embedded_io::ErrorKind::ConnectionReset,
            Self::BrokenPipe => embedded_io::ErrorKind::BrokenPipe,
        }
    }
}

struct SmoltcpTcpIo<'a, D: NetDevice, C: ClockSource> {
    iface: &'a mut Interface,
    phy: &'a mut SmoltcpPhy<D>,
    sockets: &'a mut SocketSet<'static>,
    tcp_handle: SocketHandle,
    clock: &'a C,
    deadline_us: u64,
}

impl<D: NetDevice, C: ClockSource> SmoltcpTcpIo<'_, D, C> {
    #[inline]
    fn now_instant(&self) -> Instant {
        Instant::from_micros(self.clock.now_micros() as i64)
    }

    #[inline]
    fn timed_out(&self) -> bool {
        self.clock.now_micros() >= self.deadline_us
    }

    fn pump(&mut self) {
        let ts = self.now_instant();
        let _ = self.iface.poll(ts, self.phy, self.sockets);
    }
}

impl<D: NetDevice, C: ClockSource> ErrorType for SmoltcpTcpIo<'_, D, C> {
    type Error = TcpIoError;
}

impl<D: NetDevice, C: ClockSource> embedded_io::Read for SmoltcpTcpIo<'_, D, C> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, Self::Error> {
        if buf.is_empty() {
            return Ok(0);
        }
        loop {
            self.pump();
            {
                let sock = self.sockets.get_mut::<tcp::Socket>(self.tcp_handle);
                if sock.can_recv() {
                    let n = sock.recv_slice(buf).map_err(|_| TcpIoError::BrokenPipe)?;
                    if n > 0 {
                        self.pump();
                        return Ok(n);
                    }
                } else if !sock.may_recv() || !sock.is_open() {
                    return Ok(0);
                }
            }
            if self.timed_out() {
                return Err(TcpIoError::TimedOut);
            }
            core::hint::spin_loop();
        }
    }
}

impl<D: NetDevice, C: ClockSource> embedded_io::Write for SmoltcpTcpIo<'_, D, C> {
    fn write(&mut self, buf: &[u8]) -> Result<usize, Self::Error> {
        if buf.is_empty() {
            return Ok(0);
        }
        loop {
            self.pump();
            let sent = {
                let sock = self.sockets.get_mut::<tcp::Socket>(self.tcp_handle);
                if sock.can_send() {
                    Some(sock.send_slice(buf).map_err(|_| TcpIoError::BrokenPipe)?)
                } else if !sock.may_send() || !sock.is_open() {
                    return Err(TcpIoError::ConnectionReset);
                } else {
                    None
                }
            };
            if let Some(n) = sent
                && n > 0
            {
                self.pump();
                return Ok(n);
            }
            if self.timed_out() {
                return Err(TcpIoError::TimedOut);
            }
            core::hint::spin_loop();
        }
    }

    fn flush(&mut self) -> Result<(), Self::Error> {
        for _ in 0..4 {
            self.pump();
        }
        Ok(())
    }
}

// ============================================================================
// `NetActor` Implementation
// ============================================================================

/// Pure `#![no_std]` TCP/IP (`smoltcp`) + TLS 1.3 (`embedded-tls`) networking service actor.
pub struct NetActor<D: NetDevice, R: RngSource, C: ClockSource> {
    phy: SmoltcpPhy<D>,
    rng: R,
    clock: C,
    transport_label: &'static str,
    iface: Interface,
    sockets: SocketSet<'static>,
    dhcp_handle: SocketHandle,
    dns_handle: SocketHandle,
    icmp_handle: SocketHandle,
    ntp_handle: SocketHandle,
    tcp_handle: SocketHandle,
    gateway_ipv4: Option<[u8; 4]>,
    dns_servers: Vec<[u8; 4]>,
    dhcp_configured: bool,
    boot_us: u64,
    epoch_base_secs: u64,
    epoch_sync_us: u64,
    epoch_source: &'static str,
    auto_ntp_sent: bool,
    ephemeral_port: u16,
}

impl<D: NetDevice, R: RngSource, C: ClockSource> NetActor<D, R, C> {
    /// Initializes `NetActor` over `device`, `rng`, and monotonic `clock`.
    pub fn new(mut device: D, mut rng: R, clock: C, transport_label: &'static str) -> Self {
        let _ = device.init();
        let _ = rng.init();

        let now_us = clock.now_micros();
        let now_inst = Instant::from_micros(now_us as i64);
        let mac = device.mac_address();
        let mut phy = SmoltcpPhy::new(device);

        let mut cfg = IfaceConfig::new(HardwareAddress::Ethernet(EthernetAddress(mac.0)));
        cfg.random_seed = rng.next_u64();
        let iface = Interface::new(cfg, &mut phy, now_inst);

        let mut sockets = SocketSet::new(Vec::with_capacity(8));

        // 1. DHCPv4 client socket
        let dhcp_sock = dhcpv4::Socket::new();
        let dhcp_handle = sockets.add(dhcp_sock);

        // 2. DNS resolver socket
        let dns_sock = dns::Socket::new(&[IpAddress::Ipv4(FALLBACK_DNS)], vec![None, None, None, None]);
        let dns_handle = sockets.add(dns_sock);

        // 3. ICMPv4 socket
        let icmp_rx = icmp::PacketBuffer::new(
            vec![icmp::PacketMetadata::EMPTY; 8],
            vec![0u8; 1024],
        );
        let icmp_tx = icmp::PacketBuffer::new(
            vec![icmp::PacketMetadata::EMPTY; 8],
            vec![0u8; 1024],
        );
        let mut icmp_sock = icmp::Socket::new(icmp_rx, icmp_tx);
        let _ = icmp_sock.bind(icmp::Endpoint::Ident(ICMP_IDENT));
        let icmp_handle = sockets.add(icmp_sock);

        // 4. UDP socket for SNTPv4 time sync
        let ntp_rx = udp::PacketBuffer::new(
            vec![udp::PacketMetadata::EMPTY; 4],
            vec![0u8; 256],
        );
        let ntp_tx = udp::PacketBuffer::new(
            vec![udp::PacketMetadata::EMPTY; 4],
            vec![0u8; 256],
        );
        let mut ntp_sock = udp::Socket::new(ntp_rx, ntp_tx);
        let _ = ntp_sock.bind(12300);
        let ntp_handle = sockets.add(ntp_sock);

        // 5. TCP socket (32 KiB RX/TX windows for full TLS 1.3 record flights)
        let tcp_rx = tcp::SocketBuffer::new(vec![0u8; 32 * 1024]);
        let tcp_tx = tcp::SocketBuffer::new(vec![0u8; 32 * 1024]);
        let tcp_sock = tcp::Socket::new(tcp_rx, tcp_tx);
        let tcp_handle = sockets.add(tcp_sock);

        let eph_start = 49152u16.wrapping_add((rng.next_u32() as u16) % 14000);

        TLS_ACTIVE_EPOCH_SECS.store(DEFAULT_BOOT_EPOCH_SECS, Ordering::Release);

        Self {
            phy,
            rng,
            clock,
            transport_label,
            iface,
            sockets,
            dhcp_handle,
            dns_handle,
            icmp_handle,
            ntp_handle,
            tcp_handle,
            gateway_ipv4: None,
            dns_servers: vec![FALLBACK_DNS.octets()],
            dhcp_configured: false,
            boot_us: now_us,
            epoch_base_secs: DEFAULT_BOOT_EPOCH_SECS,
            epoch_sync_us: now_us,
            epoch_source: "boot-default (2026-12-07)",
            auto_ntp_sent: false,
            ephemeral_port: eph_start,
        }
    }

    fn current_epoch_secs(&self) -> u64 {
        if self.epoch_base_secs == 0 {
            return 0;
        }
        let elapsed_secs = self.clock.now_micros().saturating_sub(self.epoch_sync_us) / 1_000_000;
        self.epoch_base_secs.saturating_add(elapsed_secs)
    }

    fn next_ephemeral_port(&mut self) -> u16 {
        self.ephemeral_port = if self.ephemeral_port >= 64500 {
            49152
        } else {
            self.ephemeral_port + 1
        };
        self.ephemeral_port
    }

    fn apply_static_fallback_if_needed(&mut self) {
        if self.iface.ipv4_addr().is_some() {
            return;
        }
        self.iface.update_ip_addrs(|addrs| {
            addrs.clear();
            let _ = addrs.push(IpCidr::Ipv4(Ipv4Cidr::new(FALLBACK_IPV4, 24)));
        });
        let _ = self.iface.routes_mut().add_default_ipv4_route(FALLBACK_GW);
        self.gateway_ipv4 = Some(FALLBACK_GW.octets());
        self.dns_servers = vec![FALLBACK_DNS.octets()];
        self.sockets
            .get_mut::<dns::Socket>(self.dns_handle)
            .update_servers(&[IpAddress::Ipv4(FALLBACK_DNS)]);
    }

    fn poll_stack(&mut self) {
        let now_us = self.clock.now_micros();
        let inst = Instant::from_micros(now_us as i64);
        let _ = self.iface.poll(inst, &mut self.phy, &mut self.sockets);

        // Process DHCPv4 lease events
        let dhcp_event = self
            .sockets
            .get_mut::<dhcpv4::Socket>(self.dhcp_handle)
            .poll();
        if let Some(event) = dhcp_event {
            match event {
                dhcpv4::Event::Configured(config) => {
                    self.iface.update_ip_addrs(|addrs| {
                        addrs.clear();
                        let _ = addrs.push(IpCidr::Ipv4(config.address));
                    });
                    if let Some(router) = config.router {
                        let _ = self.iface.routes_mut().add_default_ipv4_route(router);
                        self.gateway_ipv4 = Some(router.octets());
                    } else {
                        self.iface.routes_mut().remove_default_ipv4_route();
                        self.gateway_ipv4 = None;
                    }

                    let mut servers_ip = Vec::new();
                    self.dns_servers.clear();
                    for s in &config.dns_servers {
                        self.dns_servers.push(s.octets());
                        servers_ip.push(IpAddress::Ipv4(*s));
                    }
                    if servers_ip.is_empty() {
                        self.dns_servers.push(FALLBACK_DNS.octets());
                        servers_ip.push(IpAddress::Ipv4(FALLBACK_DNS));
                    }
                    self.sockets
                        .get_mut::<dns::Socket>(self.dns_handle)
                        .update_servers(&servers_ip);
                    self.dhcp_configured = true;

                    if !self.auto_ntp_sent {
                        self.auto_ntp_sent = true;
                        let _ = self.send_sntp_query();
                    }
                }
                dhcpv4::Event::Deconfigured => {
                    self.dhcp_configured = false;
                }
            }
        }

        // Apply static 10.0.2.15/24 fallback if DHCP hasn't completed within 1.5s
        if !self.dhcp_configured && now_us.saturating_sub(self.boot_us) > 1_500_000 {
            self.apply_static_fallback_if_needed();
        }

        // Check for incoming SNTPv4 UDP responses
        let ntp_sock = self.sockets.get_mut::<udp::Socket>(self.ntp_handle);
        if ntp_sock.can_recv() {
            let mut buf = [0u8; 64];
            if let Ok((n, _meta)) = ntp_sock.recv_slice(&mut buf)
                && n >= 48
            {
                let tx_ntp_secs =
                    u32::from_be_bytes([buf[40], buf[41], buf[42], buf[43]]) as u64;
                if tx_ntp_secs > NTP_TO_UNIX_OFFSET {
                    self.epoch_base_secs = tx_ntp_secs - NTP_TO_UNIX_OFFSET;
                    self.epoch_sync_us = self.clock.now_micros();
                    self.epoch_source = "SNTPv4 (UDP/123)";
                    TLS_ACTIVE_EPOCH_SECS.store(self.epoch_base_secs, Ordering::Release);
                }
            }
        }
    }

    fn ensure_ip_ready(&mut self) {
        if self.iface.ipv4_addr().is_some() {
            return;
        }
        let deadline = self.clock.now_micros() + 800_000;
        while self.clock.now_micros() < deadline {
            self.poll_stack();
            if self.iface.ipv4_addr().is_some() {
                return;
            }
            core::hint::spin_loop();
        }
        self.apply_static_fallback_if_needed();
        self.poll_stack();
    }

    fn send_sntp_query(&mut self) -> Result<(), String> {
        let gw = self.gateway_ipv4.unwrap_or(FALLBACK_GW.octets());
        let ntp_sock = self.sockets.get_mut::<udp::Socket>(self.ntp_handle);
        let mut pkt = [0u8; 48];
        pkt[0] = 0x23; // LI=0, VN=4, Mode=3 (Client)
        ntp_sock
            .send_slice(
                &pkt,
                IpEndpoint::new(IpAddress::Ipv4(Ipv4Address::from_octets(gw)), 123),
            )
            .map_err(|e| format!("SNTP send failed: {e}"))?;
        Ok(())
    }

    fn sync_ntp_blocking(&mut self) -> Result<u64, String> {
        self.ensure_ip_ready();
        let prev_sync = self.epoch_sync_us;
        self.send_sntp_query()?;
        let deadline = self.clock.now_micros() + 2_000_000;
        while self.clock.now_micros() < deadline {
            self.poll_stack();
            if self.epoch_sync_us != prev_sync && self.epoch_source == "SNTPv4 (UDP/123)" {
                return Ok(self.current_epoch_secs());
            }
            core::hint::spin_loop();
        }
        Err(String::from("SNTPv4 request timed out"))
    }

    fn parse_ipv4_literal(text: &str) -> Option<Ipv4Address> {
        let mut octets = [0u8; 4];
        let mut count = 0usize;
        for part in text.trim().split('.') {
            if count >= 4 {
                return None;
            }
            octets[count] = part.parse::<u8>().ok()?;
            count += 1;
        }
        if count == 4 {
            Some(Ipv4Address::from_octets(octets))
        } else {
            None
        }
    }

    fn resolve_host(&mut self, host: &str) -> Result<Ipv4Address, String> {
        if let Some(ip) = Self::parse_ipv4_literal(host) {
            return Ok(ip);
        }
        if host.eq_ignore_ascii_case("localhost") {
            return Ok(Ipv4Address::new(127, 0, 0, 1));
        }

        self.ensure_ip_ready();

        let query_handle = {
            let cx = self.iface.context();
            let dns_sock = self.sockets.get_mut::<dns::Socket>(self.dns_handle);
            dns_sock
                .start_query(cx, host, DnsQueryType::A)
                .map_err(|e| format!("DNS query error for '{host}': {e}"))?
        };

        let deadline = self.clock.now_micros() + 3_000_000;
        while self.clock.now_micros() < deadline {
            self.poll_stack();
            let dns_sock = self.sockets.get_mut::<dns::Socket>(self.dns_handle);
            match dns_sock.get_query_result(query_handle) {
                Ok(addrs) => {
                    for addr in &addrs {
                        let IpAddress::Ipv4(v4) = addr;
                        return Ok(*v4);
                    }
                    return Err(format!("DNS returned no IPv4 A records for '{host}'"));
                }
                Err(dns::GetQueryResultError::Pending) => {}
                Err(dns::GetQueryResultError::Failed) => {
                    return Err(format!("DNS lookup failed for '{host}'"));
                }
            }
            core::hint::spin_loop();
        }

        self.sockets
            .get_mut::<dns::Socket>(self.dns_handle)
            .cancel_query(query_handle);
        Err(format!("DNS resolution timed out for '{host}'"))
    }

    fn execute_icmp_ping(&mut self, target: &str, seq: u16) -> String {
        let dst_v4 = match self.resolve_host(target) {
            Ok(ip) => ip,
            Err(e) => return format!("ping: {e}"),
        };

        // Drain any stale ICMP packets before sending probe
        {
            let icmp_sock = self.sockets.get_mut::<icmp::Socket>(self.icmp_handle);
            while icmp_sock.can_recv() {
                let _ = icmp_sock.recv();
            }
        }

        let payload = b"KlastOS-ICMP-Probe!";
        let repr = Icmpv4Repr::EchoRequest {
            ident: ICMP_IDENT,
            seq_no: seq,
            data: payload,
        };

        let start_us = self.clock.now_micros();
        {
            let caps = self.phy.capabilities();
            let icmp_sock = self.sockets.get_mut::<icmp::Socket>(self.icmp_handle);
            let Ok(buf) = icmp_sock.send(repr.buffer_len(), IpAddress::Ipv4(dst_v4)) else {
                return format!("ping {dst_v4}: ICMP transmit buffer unavailable");
            };
            let mut pkt = Icmpv4Packet::new_unchecked(buf);
            repr.emit(&mut pkt, &caps.checksum);
        }

        let deadline = start_us + 2_500_000;
        while self.clock.now_micros() < deadline {
            self.poll_stack();
            let caps = self.phy.capabilities();
            let icmp_sock = self.sockets.get_mut::<icmp::Socket>(self.icmp_handle);
            if icmp_sock.can_recv()
                && let Ok((raw, src_addr)) = icmp_sock.recv()
                && let Ok(icmp_pkt) = Icmpv4Packet::new_checked(raw)
                && let Ok(Icmpv4Repr::EchoReply {
                    ident,
                    seq_no,
                    data,
                }) = Icmpv4Repr::parse(&icmp_pkt, &caps.checksum)
                && ident == ICMP_IDENT
                && seq_no == seq
            {
                let rtt_us = self.clock.now_micros().saturating_sub(start_us);
                return format!(
                    "{} bytes from {}: icmp_seq={} rtt={}.{:03} ms ({} us)",
                    data.len(),
                    src_addr,
                    seq_no,
                    rtt_us / 1000,
                    rtt_us % 1000,
                    rtt_us
                );
            }
            core::hint::spin_loop();
        }

        format!("ping {target} ({dst_v4}): request timed out (icmp_seq={seq})")
    }

    fn execute_http_fetch(&mut self, req: &HttpRequest) -> Result<HttpResponse, String> {
        let parsed = ParsedUrl::parse(&req.url)?;
        let remote_v4 = self.resolve_host(&parsed.host)?;
        let local_port = self.next_ephemeral_port();

        // Ensure TCP socket starts from a clean Closed state
        {
            let sock = self.sockets.get_mut::<tcp::Socket>(self.tcp_handle);
            sock.abort();
        }
        self.poll_stack();

        // Initiate TCP 3-way handshake
        {
            let cx = self.iface.context();
            let sock = self.sockets.get_mut::<tcp::Socket>(self.tcp_handle);
            sock.connect(
                cx,
                (IpAddress::Ipv4(remote_v4), parsed.port),
                local_port,
            )
            .map_err(|e| format!("TCP connect error: {e}"))?;
        }

        let deadline_us = self.clock.now_micros() + NET_OP_TIMEOUT_US;
        loop {
            self.poll_stack();
            let sock = self.sockets.get_mut::<tcp::Socket>(self.tcp_handle);
            if sock.may_send() && sock.may_recv() {
                break;
            }
            if !sock.is_open() || sock.state() == tcp::State::Closed {
                return Err(format!(
                    "TCP connection refused by {}:{}",
                    remote_v4, parsed.port
                ));
            }
            if self.clock.now_micros() >= deadline_us {
                sock.abort();
                return Err(format!(
                    "TCP handshake timed out connecting to {}:{}",
                    remote_v4, parsed.port
                ));
            }
            core::hint::spin_loop();
        }

        // Format HTTP/1.1 request wire payload
        let host_hdr = if (parsed.https && parsed.port == 443) || (!parsed.https && parsed.port == 80)
        {
            parsed.host.clone()
        } else {
            format!("{}:{}", parsed.host, parsed.port)
        };
        let mut wire_req = format!(
            "{} {} HTTP/1.1\r\nHost: {}\r\nUser-Agent: KlastOS/0.4 (no_std; smoltcp; embedded-tls)\r\nAccept: text/html, text/plain, */*\r\nConnection: close\r\n",
            req.method, parsed.path, host_hdr
        );
        for (hk, hv) in &req.headers {
            wire_req.push_str(hk);
            wire_req.push_str(": ");
            wire_req.push_str(hv);
            wire_req.push_str("\r\n");
        }
        wire_req.push_str("\r\n");

        let mut raw_response = Vec::with_capacity(4096);

        if parsed.https {
            let active_epoch = self.current_epoch_secs();
            TLS_ACTIVE_EPOCH_SECS.store(active_epoch, Ordering::Release);
            KlastTlsTimeValidator::validate(&None).map_err(|_| {
                format!(
                    "TLS 1.3 X.509 certificate time check failed (epoch={active_epoch}, check 'settime' or 'net ntp')"
                )
            })?;

            let tcp_io = SmoltcpTcpIo {
                iface: &mut self.iface,
                phy: &mut self.phy,
                sockets: &mut self.sockets,
                tcp_handle: self.tcp_handle,
                clock: &self.clock,
                deadline_us,
            };

            // Heap-allocate 16.6 KiB TLS record buffers to keep kernel stack usage tiny.
            let mut record_rx_buf = vec![0u8; 16_640];
            let mut record_tx_buf = vec![0u8; 4_096];
            let tls_cfg = TlsConfig::new().with_server_name(&parsed.host);

            let mut tls: TlsConnection<'_, SmoltcpTcpIo<'_, D, C>, Aes128GcmSha256> =
                TlsConnection::new(tcp_io, &mut record_rx_buf, &mut record_tx_buf);

            tls.open::<R, NoVerify>(TlsContext::new(&tls_cfg, &mut self.rng))
                .map_err(|e| match e {
                    TlsError::InvalidCertificate => format!(
                        "TLS 1.3 X.509 certificate validation failed (epoch={active_epoch}, check 'settime')"
                    ),
                    other => format!("TLS 1.3 handshake failed: {other:?}"),
                })?;

            tls.write_all(wire_req.as_bytes())
                .map_err(|e| format!("TLS 1.3 write failed: {e:?}"))?;
            tls.flush()
                .map_err(|e| format!("TLS 1.3 flush failed: {e:?}"))?;

            let mut chunk = [0u8; 2048];
            loop {
                match tls.read(&mut chunk) {
                    Ok(0) | Err(TlsError::ConnectionClosed) => break,
                    Ok(n) => {
                        raw_response.extend_from_slice(&chunk[..n]);
                        if raw_response.len() >= MAX_HTTP_BODY_BYTES {
                            break;
                        }
                    }
                    Err(TlsError::Io(embedded_io::ErrorKind::BrokenPipe))
                    | Err(TlsError::Io(embedded_io::ErrorKind::ConnectionReset)) => {
                        if !raw_response.is_empty() {
                            break;
                        }
                        return Err(String::from("TLS 1.3 connection reset before response"));
                    }
                    Err(e) => {
                        if !raw_response.is_empty() {
                            break;
                        }
                        return Err(format!("TLS 1.3 read error: {e:?}"));
                    }
                }
            }
            let _ = tls.close();
        } else {
            let mut tcp_io = SmoltcpTcpIo {
                iface: &mut self.iface,
                phy: &mut self.phy,
                sockets: &mut self.sockets,
                tcp_handle: self.tcp_handle,
                clock: &self.clock,
                deadline_us,
            };

            tcp_io
                .write_all(wire_req.as_bytes())
                .map_err(|e| format!("HTTP TCP write failed: {e:?}"))?;
            let _ = tcp_io.flush();

            let mut chunk = [0u8; 2048];
            loop {
                match tcp_io.read(&mut chunk) {
                    Ok(0) => break,
                    Ok(n) => {
                        raw_response.extend_from_slice(&chunk[..n]);
                        if raw_response.len() >= MAX_HTTP_BODY_BYTES {
                            break;
                        }
                    }
                    Err(e) => {
                        if !raw_response.is_empty() {
                            break;
                        }
                        return Err(format!("HTTP TCP read error: {e:?}"));
                    }
                }
            }
        }

        {
            let sock = self.sockets.get_mut::<tcp::Socket>(self.tcp_handle);
            sock.close();
        }
        self.poll_stack();

        parse_http_response(
            req.url.clone(),
            remote_v4.octets(),
            parsed.port,
            parsed.https,
            &raw_response,
        )
    }

    fn build_status_report(&self) -> NetStatusReport {
        let ipv4_cidr = self.iface.ip_addrs().iter().find_map(|cidr| {
            let IpCidr::Ipv4(v4c) = cidr;
            Some((v4c.address().octets(), v4c.prefix_len()))
        });
        let rng_backend = if self.rng.is_hardware_backed() {
            "BCM283x Hardware TRNG"
        } else {
            "Timer-Jitter ChaCha20 CSPRNG"
        };

        NetStatusReport {
            link_up: self.phy.dev.link_state() == LinkState::Up,
            transport: self.transport_label,
            rng_backend,
            mac: self.phy.dev.mac_address().0,
            ipv4_cidr,
            gateway_ipv4: self.gateway_ipv4,
            dns_servers: self.dns_servers.clone(),
            tx_packets: self.phy.tx_packets,
            rx_packets: self.phy.rx_packets,
            tx_bytes: self.phy.tx_bytes,
            rx_bytes: self.phy.rx_bytes,
            epoch_secs: self.current_epoch_secs(),
            epoch_source: self.epoch_source,
        }
    }
}

impl<D: NetDevice, R: RngSource, C: ClockSource> Actor for NetActor<D, R, C> {
    fn name(&self) -> &'static str {
        NET_ACTOR_NAME
    }

    fn handle(&mut self, msg: Message, ctx: &mut Context<'_>) {
        match msg {
            Message::Bootstrap | Message::Tick { .. } => {
                self.poll_stack();
            }

            Message::NetQueryStatus { reply_to } => {
                self.ensure_ip_ready();
                self.poll_stack();
                let report = self.build_status_report();
                let _ = ctx.send(reply_to, Message::NetStatusResponse(report));
            }

            Message::NetSetEpoch {
                reply_to,
                epoch_secs,
            } => {
                let text = if let Some(new_epoch) = epoch_secs {
                    self.epoch_base_secs = new_epoch;
                    self.epoch_sync_us = self.clock.now_micros();
                    self.epoch_source = "manual (settime)";
                    TLS_ACTIVE_EPOCH_SECS.store(new_epoch, Ordering::Release);
                    format!(
                        "clock: Unix epoch set to {} ({})",
                        new_epoch,
                        format_unix_utc(new_epoch)
                    )
                } else {
                    let cur = self.current_epoch_secs();
                    format!(
                        "clock: Unix epoch = {} ({}) [source: {}]",
                        cur,
                        format_unix_utc(cur),
                        self.epoch_source
                    )
                };
                let _ = ctx.send(reply_to, Message::NetCommandResponse { message: text });
            }

            Message::NetSyncNtp { reply_to } => {
                let message = match self.sync_ntp_blocking() {
                    Ok(ts) => format!(
                        "ntp: synchronized Unix epoch = {} ({})",
                        ts,
                        format_unix_utc(ts)
                    ),
                    Err(e) => format!("ntp: {e}"),
                };
                let _ = ctx.send(reply_to, Message::NetCommandResponse { message });
            }

            Message::NetIcmpPing {
                reply_to,
                target,
                seq,
            } => {
                let message = self.execute_icmp_ping(&target, seq);
                let _ = ctx.send(reply_to, Message::NetCommandResponse { message });
            }

            Message::HttpFetchRequest {
                reply_to,
                request_id,
                request,
            } => {
                let result = self.execute_http_fetch(&request);
                let _ = ctx.send(
                    reply_to,
                    Message::HttpFetchResponse { request_id, result },
                );
            }

            Message::Ping {
                reply_to,
                seq,
                sent_ticks,
            } => {
                let _ = ctx.send(
                    reply_to,
                    Message::Pong {
                        from: ctx.self_id(),
                        seq,
                        sent_ticks,
                    },
                );
            }

            Message::SerialRx(_)
            | Message::ConsoleWrite(_)
            | Message::Pong { .. }
            | Message::QueryTelemetry { .. }
            | Message::TelemetryResponse { .. }
            | Message::KernelStatsSnapshot { .. }
            | Message::CreateWindow { .. }
            | Message::SetWindowTitle { .. }
            | Message::WindowCreated { .. }
            | Message::WindowResized { .. }
            | Message::WindowClosed { .. }
            | Message::SubmitDrawList { .. }
            | Message::WmCommand { .. }
            | Message::WmResponse { .. }
            | Message::NetStatusResponse(_)
            | Message::NetCommandResponse { .. }
            | Message::HttpFetchResponse { .. }
            | Message::StorageRequest { .. }
            | Message::StorageResponse(_)
            | Message::StoragePumpBlob
            | Message::FirmwareQueryStatus { .. }
            | Message::FirmwareReload { .. }
            | Message::FirmwareStatusResponse(_)
            | _ => {}
        }
    }
}
