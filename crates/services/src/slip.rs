// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 KlastOS Contributors

//! RFC 1055 SLIP-over-UART [`klastos_hal::NetDevice`] driver with L2 ARP synthesis,
//! local IPv4 loopback, and an automatic standalone virtual gateway fallback.
//!
//! Bridges `smoltcp` (Ethernet II medium) over any secondary [`klastos_hal::UartDevice`]
//! (such as BCM283x `MiniUart` wired to QEMU's second `-serial` port and `tools/slip_gateway.py`
//! on the host macOS/Linux machine).

use alloc::collections::VecDeque;
use alloc::vec::Vec;

use klastos_hal::{HalError, LinkState, MacAddress, NetDevice, UartDevice};

const ETH_HEADER_LEN: usize = 14;
const MTU_BYTES: usize = 1500;
const MAX_ETH_FRAME: usize = ETH_HEADER_LEN + MTU_BYTES;

// RFC 1055 SLIP framing bytes
const SLIP_END: u8 = 0xC0;
const SLIP_ESC: u8 = 0xDB;
const SLIP_ESC_END: u8 = 0xDC;
const SLIP_ESC_ESC: u8 = 0xDD;

const LOCAL_MAC: [u8; 6] = [0x02, 0x4B, 0x4C, 0x53, 0x54, 0x01]; // "KLST\x01"
const PEER_MAC: [u8; 6] = [0x02, 0x4B, 0x4C, 0x53, 0x54, 0x02]; // "KLST\x02"

const VIRTUAL_CLIENT_IP: [u8; 4] = [10, 0, 2, 15];
const VIRTUAL_GW_IP: [u8; 4] = [10, 0, 2, 2];
const VIRTUAL_DNS_IP: [u8; 4] = [10, 0, 2, 3];

const MAX_RX_QUEUE_FRAMES: usize = 32;
const MAX_TX_SERIAL_FIFO: usize = 32 * 1024;
const UART_BYTES_PER_PUMP: usize = 2048;

const FALLBACK_HTTP_RESPONSE: &[u8] = b"HTTP/1.1 200 OK\r\n\
Server: KlastOS-VirtualGateway/0.6\r\n\
Content-Type: text/html; charset=utf-8\r\n\
Connection: close\r\n\r\n\
<html><head><title>KlastOS Native Web Portal</title>\
<style>body { background: red; }</style>\
<script>window.__evil_tracker = 1;</script></head>\
<body>\
<div id=\"cookie-banner\"><p>COOKIE CONSENT BANNER: Accept 412 Ad Partners!</p></div>\
<h1>KlastOS Distraction-Free Web</h1>\
<p>Rendered natively inside <code>KlastBrowserActor</code> with zero POSIX bloat.</p>\
<blockquote>Everything in KlastOS is an isolated message-passing actor.</blockquote>\
<h2>Core Engine Capabilities</h2>\
<ul>\
<li>Strips scripts, styles, and cookie-consent banners automatically</li>\
<li>Rewrites tracking links and heavy web frontends</li>\
<li>Exports any page to clean Markdown on FAT32 via <code>s</code></li>\
</ul>\
<h3>Example Actor Message</h3>\
<pre>ctx.send(net_id, Message::HttpFetchRequest { reply_to, request_id, request })?;</pre>\
<p>Explore more: <a href=\"/architecture?utm_source=portal&amp;fbclid=998877\">Actor Microkernel Deep-Dive</a> | \
<a href=\"https://en.wikipedia.org/wiki/Microkernel?utm_medium=web&amp;gclid=123\">Wikipedia: Microkernel</a> | \
<a href=\"https://www.reddit.com/r/osdev?utm_campaign=klast\">r/osdev Community</a></p>\
</body></html>\n";

const FALLBACK_HTTP_ARCH_RESPONSE: &[u8] = b"HTTP/1.1 200 OK\r\n\
Server: KlastOS-VirtualGateway/0.6\r\n\
Content-Type: text/html; charset=utf-8\r\n\
Connection: close\r\n\r\n\
<html><head><title>KlastOS Actor Architecture</title></head>\
<body>\
<div class=\"onetrust-consent-sdk\">Hidden GDPR Popup</div>\
<h1>Actor Microkernel Deep-Dive</h1>\
<p>Welcome to the <code>/architecture</code> subpage (tracking parameters were stripped!).</p>\
<blockquote>No shared mutable state: Compositor, Storage, Net, Editor, and Browser communicate purely via typed messages.</blockquote>\
<h2>Active Subsystem Actors</h2>\
<ul>\
<li><code>CompositorActor</code>: KlastWM Tiling and Monocle framebuffer compositor</li>\
<li><code>StorageActor</code>: Isolated FAT32 SD/EMMC persistence</li>\
<li><code>KlastEditActor</code>: Modal editor with Plan 9 Acme tag bar</li>\
</ul>\
<p>Return to <a href=\"/\">KlastOS Portal Home</a>.</p>\
</body></html>\n";

/// RFC 1055 SLIP-over-UART Layer-2/Layer-3 adapter implementing [`NetDevice`].
pub struct SlipNetDevice<U: UartDevice> {
    uart: U,
    initialized: bool,
    mac: MacAddress,
    rx_frames: VecDeque<Vec<u8>>,
    tx_serial_fifo: VecDeque<u8>,
    slip_rx_buf: Vec<u8>,
    slip_in_escape: bool,
    host_slip_active: bool,
    // Virtual TCP fallback state (only used when no external host SLIP bridge is attached)
    v_tcp_client_ip: [u8; 4],
    v_tcp_client_port: u16,
    v_tcp_server_seq: u32,
}

impl<U: UartDevice> SlipNetDevice<U> {
    /// Wraps `uart` (e.g., `MiniUart::new_transport()`) as a SLIP-backed [`NetDevice`].
    pub fn new(uart: U) -> Self {
        Self {
            uart,
            initialized: false,
            mac: MacAddress(LOCAL_MAC),
            rx_frames: VecDeque::with_capacity(16),
            tx_serial_fifo: VecDeque::with_capacity(4096),
            slip_rx_buf: Vec::with_capacity(MTU_BYTES),
            slip_in_escape: false,
            host_slip_active: false,
            v_tcp_client_ip: [0; 4],
            v_tcp_client_port: 0,
            v_tcp_server_seq: 0x4B4C_5354,
        }
    }

    /// Returns `true` if an external SLIP peer on the UART link has exchanged SLIP framing.
    pub const fn is_host_bridge_attached(&self) -> bool {
        self.host_slip_active
    }

    fn enqueue_eth_ipv4(&mut self, ip_packet: &[u8]) {
        if ip_packet.len() < 20 || ip_packet.len() > MTU_BYTES {
            return;
        }
        if self.rx_frames.len() >= MAX_RX_QUEUE_FRAMES {
            return;
        }
        let mut frame = Vec::with_capacity(ETH_HEADER_LEN + ip_packet.len());
        frame.extend_from_slice(&LOCAL_MAC);
        frame.extend_from_slice(&PEER_MAC);
        frame.extend_from_slice(&0x0800u16.to_be_bytes());
        frame.extend_from_slice(ip_packet);
        self.rx_frames.push_back(frame);
    }

    fn pump_serial_io(&mut self) {
        // 1. Drain staged SLIP TX bytes into hardware UART TX FIFO without blocking.
        for _ in 0..UART_BYTES_PER_PUMP {
            let Some(&byte) = self.tx_serial_fifo.front() else {
                break;
            };
            if self.uart.try_write_byte(byte).is_ok() {
                self.tx_serial_fifo.pop_front();
            } else {
                break;
            }
        }

        // 2. Decode incoming SLIP RX bytes from hardware UART RX FIFO.
        for _ in 0..UART_BYTES_PER_PUMP {
            let Some(byte) = self.uart.try_read_byte() else {
                break;
            };
            match byte {
                SLIP_END => {
                    self.host_slip_active = true;
                    self.slip_in_escape = false;
                    if self.slip_rx_buf.len() >= 20 {
                        let pkt = core::mem::replace(
                            &mut self.slip_rx_buf,
                            Vec::with_capacity(MTU_BYTES),
                        );
                        self.enqueue_eth_ipv4(&pkt);
                    } else {
                        self.slip_rx_buf.clear();
                    }
                }
                SLIP_ESC => {
                    self.host_slip_active = true;
                    self.slip_in_escape = true;
                }
                b => {
                    let decoded = if self.slip_in_escape {
                        self.slip_in_escape = false;
                        match b {
                            SLIP_ESC_END => SLIP_END,
                            SLIP_ESC_ESC => SLIP_ESC,
                            other => other,
                        }
                    } else {
                        b
                    };
                    if self.slip_rx_buf.len() < MTU_BYTES {
                        self.slip_rx_buf.push(decoded);
                    } else {
                        // Oversized corrupt frame; reset buffer until next SLIP_END.
                        self.slip_rx_buf.clear();
                    }
                }
            }
        }
    }

    fn encode_slip_packet(&mut self, ip_packet: &[u8]) {
        if self.tx_serial_fifo.len() + ip_packet.len() * 2 + 2 > MAX_TX_SERIAL_FIFO {
            return;
        }
        self.tx_serial_fifo.push_back(SLIP_END);
        for &b in ip_packet {
            match b {
                SLIP_END => {
                    self.tx_serial_fifo.push_back(SLIP_ESC);
                    self.tx_serial_fifo.push_back(SLIP_ESC_END);
                }
                SLIP_ESC => {
                    self.tx_serial_fifo.push_back(SLIP_ESC);
                    self.tx_serial_fifo.push_back(SLIP_ESC_ESC);
                }
                other => self.tx_serial_fifo.push_back(other),
            }
        }
        self.tx_serial_fifo.push_back(SLIP_END);
    }

    /// Synthesizes an Ethernet ARP Reply for point-to-point SLIP routing.
    fn handle_arp(&mut self, arp_frame: &[u8]) {
        if arp_frame.len() < 42 {
            return;
        }
        let arp = &arp_frame[14..42];
        let oper = u16::from_be_bytes([arp[6], arp[7]]);
        if oper != 1 {
            return;
        }
        let sender_mac = &arp[8..14];
        let sender_ip = &arp[14..18];
        let target_ip = &arp[24..28];

        // Ignore gratuitous ARP probes for our own IP.
        if sender_ip == target_ip {
            return;
        }

        let mut reply = Vec::with_capacity(42);
        // Ethernet header
        reply.extend_from_slice(sender_mac);
        reply.extend_from_slice(&PEER_MAC);
        reply.extend_from_slice(&0x0806u16.to_be_bytes());
        // ARP payload: HTYPE=1 (Ethernet), PTYPE=0x0800 (IPv4), HLEN=6, PLEN=4, OPER=2 (Reply)
        reply.extend_from_slice(&[0x00, 0x01, 0x08, 0x00, 0x06, 0x04, 0x00, 0x02]);
        reply.extend_from_slice(&PEER_MAC);
        reply.extend_from_slice(target_ip);
        reply.extend_from_slice(sender_mac);
        reply.extend_from_slice(sender_ip);

        if self.rx_frames.len() < MAX_RX_QUEUE_FRAMES {
            self.rx_frames.push_back(reply);
        }
    }

    fn ipv4_checksum(header: &[u8]) -> u16 {
        let mut sum = 0u32;
        let mut i = 0usize;
        while i + 1 < header.len() {
            sum += u16::from_be_bytes([header[i], header[i + 1]]) as u32;
            i += 2;
        }
        if i < header.len() {
            sum += (header[i] as u32) << 8;
        }
        while (sum >> 16) != 0 {
            sum = (sum & 0xFFFF) + (sum >> 16);
        }
        !(sum as u16)
    }

    fn transport_checksum(src_ip: [u8; 4], dst_ip: [u8; 4], proto: u8, seg: &[u8]) -> u16 {
        let mut sum = 0u32;
        sum += u16::from_be_bytes([src_ip[0], src_ip[1]]) as u32;
        sum += u16::from_be_bytes([src_ip[2], src_ip[3]]) as u32;
        sum += u16::from_be_bytes([dst_ip[0], dst_ip[1]]) as u32;
        sum += u16::from_be_bytes([dst_ip[2], dst_ip[3]]) as u32;
        sum += proto as u32;
        sum += seg.len() as u32;

        let mut i = 0usize;
        while i + 1 < seg.len() {
            sum += u16::from_be_bytes([seg[i], seg[i + 1]]) as u32;
            i += 2;
        }
        if i < seg.len() {
            sum += (seg[i] as u32) << 8;
        }
        while (sum >> 16) != 0 {
            sum = (sum & 0xFFFF) + (sum >> 16);
        }
        let res = !(sum as u16);
        if proto == 17 && res == 0 {
            0xFFFF
        } else {
            res
        }
    }

    fn build_ipv4_packet(src_ip: [u8; 4], dst_ip: [u8; 4], proto: u8, payload: &[u8]) -> Vec<u8> {
        let total_len = (20 + payload.len()) as u16;
        let mut pkt = Vec::with_capacity(total_len as usize);
        pkt.push(0x45);
        pkt.push(0x00);
        pkt.extend_from_slice(&total_len.to_be_bytes());
        pkt.extend_from_slice(&0x1234u16.to_be_bytes());
        pkt.extend_from_slice(&0x4000u16.to_be_bytes()); // DF
        pkt.push(64);
        pkt.push(proto);
        pkt.extend_from_slice(&[0, 0]); // checksum placeholder
        pkt.extend_from_slice(&src_ip);
        pkt.extend_from_slice(&dst_ip);
        let csum = Self::ipv4_checksum(&pkt[..20]);
        pkt[10..12].copy_from_slice(&csum.to_be_bytes());
        pkt.extend_from_slice(payload);
        pkt
    }

    fn build_udp_ipv4(
        src_ip: [u8; 4],
        src_port: u16,
        dst_ip: [u8; 4],
        dst_port: u16,
        data: &[u8],
    ) -> Vec<u8> {
        let udp_len = (8 + data.len()) as u16;
        let mut udp = Vec::with_capacity(udp_len as usize);
        udp.extend_from_slice(&src_port.to_be_bytes());
        udp.extend_from_slice(&dst_port.to_be_bytes());
        udp.extend_from_slice(&udp_len.to_be_bytes());
        udp.extend_from_slice(&[0, 0]);
        udp.extend_from_slice(data);
        let csum = Self::transport_checksum(src_ip, dst_ip, 17, &udp);
        udp[6..8].copy_from_slice(&csum.to_be_bytes());
        Self::build_ipv4_packet(src_ip, dst_ip, 17, &udp)
    }

    fn build_tcp_ipv4(
        src_ip: [u8; 4],
        src_port: u16,
        dst_ip: [u8; 4],
        dst_port: u16,
        seq: u32,
        ack: u32,
        flags: u8,
        data: &[u8],
    ) -> Vec<u8> {
        let mut tcp = Vec::with_capacity(20 + data.len());
        tcp.extend_from_slice(&src_port.to_be_bytes());
        tcp.extend_from_slice(&dst_port.to_be_bytes());
        tcp.extend_from_slice(&seq.to_be_bytes());
        tcp.extend_from_slice(&ack.to_be_bytes());
        tcp.push(0x50); // 20-byte header
        tcp.push(flags);
        tcp.extend_from_slice(&16384u16.to_be_bytes());
        tcp.extend_from_slice(&[0, 0]);
        tcp.extend_from_slice(&[0, 0]);
        tcp.extend_from_slice(data);
        let csum = Self::transport_checksum(src_ip, dst_ip, 6, &tcp);
        tcp[16..18].copy_from_slice(&csum.to_be_bytes());
        Self::build_ipv4_packet(src_ip, dst_ip, 6, &tcp)
    }

    /// Standalone virtual network peer (`10.0.2.2` / `10.0.2.3`) active only when QEMU runs
    /// without an external SLIP daemon attached to `UART1`.
    fn handle_virtual_peer_fallback(&mut self, ip_pkt: &[u8]) {
        if ip_pkt.len() < 20 || (ip_pkt[0] >> 4) != 4 {
            return;
        }
        let ihl = ((ip_pkt[0] & 0x0F) as usize) * 4;
        if ip_pkt.len() < ihl {
            return;
        }
        let proto = ip_pkt[9];
        let src_ip = [ip_pkt[12], ip_pkt[13], ip_pkt[14], ip_pkt[15]];
        let dst_ip = [ip_pkt[16], ip_pkt[17], ip_pkt[18], ip_pkt[19]];
        let payload = &ip_pkt[ihl..];

        match proto {
            // ICMPv4 Echo Request -> Echo Reply from virtual gateway 10.0.2.2
            1 if dst_ip == VIRTUAL_GW_IP && payload.len() >= 8 && payload[0] == 8 => {
                let mut icmp = payload.to_vec();
                icmp[0] = 0; // Echo Reply
                icmp[2] = 0;
                icmp[3] = 0;
                let csum = Self::ipv4_checksum(&icmp);
                icmp[2..4].copy_from_slice(&csum.to_be_bytes());
                let reply = Self::build_ipv4_packet(dst_ip, src_ip, 1, &icmp);
                self.enqueue_eth_ipv4(&reply);
            }

            // UDP: DHCPv4 (port 67), DNS (port 53), SNTP (port 123)
            17 if payload.len() >= 8 => {
                let src_port = u16::from_be_bytes([payload[0], payload[1]]);
                let dst_port = u16::from_be_bytes([payload[2], payload[3]]);
                let udp_data = &payload[8..];

                if dst_port == 67 && udp_data.len() >= 240 {
                    // DHCPv4 Discover (1) -> Offer (2), Request (3) -> Ack (5)
                    if udp_data[236..240] != [99, 130, 83, 99] {
                        return;
                    }
                    let mut msg_type = 0u8;
                    let mut idx = 240usize;
                    while idx < udp_data.len() {
                        let opt = udp_data[idx];
                        if opt == 255 {
                            break;
                        }
                        if opt == 0 {
                            idx += 1;
                            continue;
                        }
                        if idx + 1 >= udp_data.len() {
                            break;
                        }
                        let olen = udp_data[idx + 1] as usize;
                        if opt == 53 && olen >= 1 && idx + 2 < udp_data.len() {
                            msg_type = udp_data[idx + 2];
                        }
                        idx += 2 + olen;
                    }
                    let reply_type = match msg_type {
                        1 => 2, // Offer
                        3 => 5, // Ack
                        _ => return,
                    };

                    let mut bootp = alloc::vec![0u8; 300];
                    bootp[0] = 2; // BOOTREPLY
                    bootp[1] = 1;
                    bootp[2] = 6;
                    bootp[4..8].copy_from_slice(&udp_data[4..8]); // xid
                    bootp[10..12].copy_from_slice(&udp_data[10..12]); // flags
                    bootp[16..20].copy_from_slice(&VIRTUAL_CLIENT_IP); // yiaddr
                    bootp[20..24].copy_from_slice(&VIRTUAL_GW_IP); // siaddr
                    bootp[28..44].copy_from_slice(&udp_data[28..44]); // chaddr
                    bootp[236..240].copy_from_slice(&[99, 130, 83, 99]);

                    let mut o = 240usize;
                    // Option 53: DHCP Message Type
                    bootp[o..o + 3].copy_from_slice(&[53, 1, reply_type]);
                    o += 3;
                    // Option 54: Server Identifier
                    bootp[o..o + 2].copy_from_slice(&[54, 4]);
                    bootp[o + 2..o + 6].copy_from_slice(&VIRTUAL_GW_IP);
                    o += 6;
                    // Option 51: Lease Time (3600s)
                    bootp[o..o + 6].copy_from_slice(&[51, 4, 0, 0, 0x0E, 0x10]);
                    o += 6;
                    // Option 1: Subnet Mask (255.255.255.0)
                    bootp[o..o + 6].copy_from_slice(&[1, 4, 255, 255, 255, 0]);
                    o += 6;
                    // Option 3: Router (10.0.2.2)
                    bootp[o..o + 2].copy_from_slice(&[3, 4]);
                    bootp[o + 2..o + 6].copy_from_slice(&VIRTUAL_GW_IP);
                    o += 6;
                    // Option 6: DNS Server (10.0.2.3)
                    bootp[o..o + 2].copy_from_slice(&[6, 4]);
                    bootp[o + 2..o + 6].copy_from_slice(&VIRTUAL_DNS_IP);
                    o += 6;
                    // End option
                    bootp[o] = 255;
                    bootp.truncate(o + 1);

                    let pkt = Self::build_udp_ipv4(
                        VIRTUAL_GW_IP,
                        67,
                        [255, 255, 255, 255],
                        src_port,
                        &bootp,
                    );
                    self.enqueue_eth_ipv4(&pkt);
                } else if dst_port == 53 && udp_data.len() >= 12 {
                    // Minimal DNS responder mapping queries -> 10.0.2.2
                    let mut qend = 12usize;
                    while qend < udp_data.len() && udp_data[qend] != 0 {
                        let llen = udp_data[qend] as usize;
                        qend += 1 + llen;
                    }
                    if qend + 5 > udp_data.len() {
                        return;
                    }
                    let qsection_end = qend + 5;
                    let mut dns = Vec::with_capacity(qsection_end + 16);
                    dns.extend_from_slice(&udp_data[0..2]); // txid
                    dns.extend_from_slice(&[0x81, 0x80]); // standard query response, no error
                    dns.extend_from_slice(&[0x00, 0x01]); // QDCOUNT = 1
                    dns.extend_from_slice(&[0x00, 0x01]); // ANCOUNT = 1
                    dns.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]);
                    dns.extend_from_slice(&udp_data[12..qsection_end]);
                    // Answer: pointer 0xC00C, TYPE A (1), CLASS IN (1), TTL 60, RDLENGTH 4, 10.0.2.2
                    dns.extend_from_slice(&[
                        0xC0, 0x0C, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x00, 60, 0x00, 0x04,
                    ]);
                    dns.extend_from_slice(&VIRTUAL_GW_IP);
                    let pkt = Self::build_udp_ipv4(dst_ip, 53, src_ip, src_port, &dns);
                    self.enqueue_eth_ipv4(&pkt);
                } else if dst_port == 123 && udp_data.len() >= 48 {
                    // SNTPv4 response (2026-12-07T22:00:00Z = Unix 1796680800 + NTP offset 2208988800)
                    let ntp_secs: u32 = 1_796_680_800u64.wrapping_add(2_208_988_800) as u32;
                    let mut ntp = [0u8; 48];
                    ntp[0] = 0x24; // LI=0, VN=4, Mode=4 (Server)
                    ntp[1] = 1; // Stratum 1
                    ntp[24..32].copy_from_slice(&udp_data[40..48]); // Originate = client Transmit
                    ntp[32..36].copy_from_slice(&ntp_secs.to_be_bytes());
                    ntp[40..44].copy_from_slice(&ntp_secs.to_be_bytes());
                    let pkt = Self::build_udp_ipv4(dst_ip, 123, src_ip, src_port, &ntp);
                    self.enqueue_eth_ipv4(&pkt);
                }
            }

            // Minimal virtual HTTP server at 10.0.2.2:80 for standalone testing
            6 if dst_ip == VIRTUAL_GW_IP && payload.len() >= 20 => {
                let src_port = u16::from_be_bytes([payload[0], payload[1]]);
                let dst_port = u16::from_be_bytes([payload[2], payload[3]]);
                if dst_port != 80 {
                    // Reset unsupported ports cleanly when standalone
                    let seq = u32::from_be_bytes([payload[4], payload[5], payload[6], payload[7]]);
                    let rst = Self::build_tcp_ipv4(
                        dst_ip,
                        dst_port,
                        src_ip,
                        src_port,
                        0,
                        seq.wrapping_add(1),
                        0x14, // RST | ACK
                        &[],
                    );
                    self.enqueue_eth_ipv4(&rst);
                    return;
                }
                let seq = u32::from_be_bytes([payload[4], payload[5], payload[6], payload[7]]);
                let data_off = ((payload[12] >> 4) as usize) * 4;
                let flags = payload[13];
                let tcp_data = if payload.len() >= data_off {
                    &payload[data_off..]
                } else {
                    &[]
                };

                if (flags & 0x02) != 0 {
                    // SYN -> SYN+ACK
                    self.v_tcp_client_ip = src_ip;
                    self.v_tcp_client_port = src_port;
                    self.v_tcp_server_seq = self.v_tcp_server_seq.wrapping_add(64_000);
                    let synack = Self::build_tcp_ipv4(
                        dst_ip,
                        80,
                        src_ip,
                        src_port,
                        self.v_tcp_server_seq,
                        seq.wrapping_add(1),
                        0x12, // SYN | ACK
                        &[],
                    );
                    self.v_tcp_server_seq = self.v_tcp_server_seq.wrapping_add(1);
                    self.enqueue_eth_ipv4(&synack);
                } else if !tcp_data.is_empty() && src_port == self.v_tcp_client_port {
                    // HTTP request payload -> route `/architecture` vs `/`
                    let payload_bytes = if tcp_data.starts_with(b"GET /architecture") {
                        FALLBACK_HTTP_ARCH_RESPONSE
                    } else {
                        FALLBACK_HTTP_RESPONSE
                    };
                    let next_ack = seq.wrapping_add(tcp_data.len() as u32);
                    let resp = Self::build_tcp_ipv4(
                        dst_ip,
                        80,
                        src_ip,
                        src_port,
                        self.v_tcp_server_seq,
                        next_ack,
                        0x19, // FIN | PSH | ACK
                        payload_bytes,
                    );
                    self.v_tcp_server_seq = self
                        .v_tcp_server_seq
                        .wrapping_add(payload_bytes.len() as u32 + 1);
                    self.enqueue_eth_ipv4(&resp);
                } else if (flags & 0x01) != 0 {
                    // FIN -> ACK
                    let finack = Self::build_tcp_ipv4(
                        dst_ip,
                        80,
                        src_ip,
                        src_port,
                        self.v_tcp_server_seq,
                        seq.wrapping_add(1),
                        0x10, // ACK
                        &[],
                    );
                    self.enqueue_eth_ipv4(&finack);
                }
            }

            _ => {}
        }
    }
}

impl<U: UartDevice> NetDevice for SlipNetDevice<U> {
    fn init(&mut self) -> Result<(), HalError> {
        self.uart.init()?;
        // Emit initial SLIP_END delimiter to announce readiness on the serial line.
        self.tx_serial_fifo.push_back(SLIP_END);
        self.initialized = true;
        self.pump_serial_io();
        Ok(())
    }

    fn mac_address(&self) -> MacAddress {
        self.mac
    }

    fn mtu(&self) -> usize {
        MTU_BYTES
    }

    fn link_state(&self) -> LinkState {
        if self.initialized {
            LinkState::Up
        } else {
            LinkState::Down
        }
    }

    fn can_transmit(&self) -> bool {
        self.initialized && self.tx_serial_fifo.len() + (MTU_BYTES * 2) <= MAX_TX_SERIAL_FIFO
    }

    fn transmit(&mut self, frame: &[u8]) -> Result<(), HalError> {
        if !self.initialized {
            return Err(HalError::NotInitialized);
        }
        if frame.len() < ETH_HEADER_LEN || frame.len() > MAX_ETH_FRAME {
            return Err(HalError::InvalidConfig);
        }

        self.pump_serial_io();

        let ethertype = u16::from_be_bytes([frame[12], frame[13]]);
        match ethertype {
            0x0806 => {
                // Synthesize point-to-point ARP reply locally
                self.handle_arp(frame);
            }
            0x0800 => {
                let ip_pkt = &frame[ETH_HEADER_LEN..];
                if ip_pkt.len() >= 20 {
                    let src_ip = [ip_pkt[12], ip_pkt[13], ip_pkt[14], ip_pkt[15]];
                    let dst_ip = [ip_pkt[16], ip_pkt[17], ip_pkt[18], ip_pkt[19]];

                    // Loopback shortcut (`127.0.0.0/8` or local self-IP)
                    if dst_ip[0] == 127 || (src_ip != [0, 0, 0, 0] && dst_ip == src_ip) {
                        self.enqueue_eth_ipv4(ip_pkt);
                        return Ok(());
                    }

                    // Always transmit RFC 1055 SLIP packet over secondary UART
                    self.encode_slip_packet(ip_pkt);
                    self.pump_serial_io();

                    // If no external host SLIP bridge is attached to UART1, service locally
                    if !self.host_slip_active {
                        self.handle_virtual_peer_fallback(ip_pkt);
                    }
                }
            }
            _ => {}
        }

        Ok(())
    }

    fn receive(&mut self, buffer: &mut [u8]) -> Result<Option<usize>, HalError> {
        if !self.initialized {
            return Err(HalError::NotInitialized);
        }

        self.pump_serial_io();

        let Some(frame) = self.rx_frames.pop_front() else {
            return Ok(None);
        };
        if buffer.len() < frame.len() {
            return Err(HalError::BufferExhausted);
        }
        buffer[..frame.len()].copy_from_slice(&frame);
        Ok(Some(frame.len()))
    }
}
