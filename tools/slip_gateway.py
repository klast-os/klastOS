#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-only
# Copyright (C) 2026 KlastOS Contributors
#
# User-mode macOS/Linux SLIP-over-UART Gateway & TLS 1.3 Testbed for KlastOS.
#
# Attaches to QEMU's second serial port (`UART1` / `MiniUart`) via named pipe (`-serial pipe:...`)
# or PTY/socket without requiring `sudo` / `utun` root privileges:
#   - Leases 10.0.2.15/24 via DHCPv4 (gateway 10.0.2.2, DNS 10.0.2.3)
#   - Answers DNS queries (resolving `klastos.host` / `klastos.local` -> 10.0.2.2, plus host DNS)
#   - Answers SNTPv4 queries (UDP/123) with current host Unix wall-clock epoch
#   - Answers ICMPv4 Echo (`ping 10.0.2.2`)
#   - Serves HTTP/1.1 on `http://klastos.host/` (10.0.2.2:80)
#   - Serves real OpenSSL TLS 1.3 HTTPS on `https://klastos.host/` (10.0.2.2:443) using an
#     auto-generated ECDSA P-256 X.509 certificate + `ssl.MemoryBIO`
#   - Forwards outbound TCP connections aimed at external IPs through host `socket` NAT when online.

import argparse
import os
import select
import socket
import ssl
import struct
import subprocess
import tempfile
import time

SLIP_END = 0xC0
SLIP_ESC = 0xDB
SLIP_ESC_END = 0xDC
SLIP_ESC_ESC = 0xDD

CLIENT_IP = socket.inet_aton("10.0.2.15")
GW_IP = socket.inet_aton("10.0.2.2")
DNS_IP = socket.inet_aton("10.0.2.3")


def ipv4_checksum(data: bytes) -> int:
    if len(data) & 1:
        data += b"\x00"
    s = sum(struct.unpack(f"!{len(data) // 2}H", data))
    while s >> 16:
        s = (s & 0xFFFF) + (s >> 16)
    return (~s) & 0xFFFF


def l4_checksum(src_ip: bytes, dst_ip: bytes, proto: int, seg: bytes) -> int:
    pseudo = src_ip + dst_ip + struct.pack("!BBH", 0, proto, len(seg))
    csum = ipv4_checksum(pseudo + seg)
    if proto == 17 and csum == 0:
        return 0xFFFF
    return csum


def build_ipv4(src_ip: bytes, dst_ip: bytes, proto: int, payload: bytes) -> bytes:
    total = 20 + len(payload)
    hdr = struct.pack("!BBHHHBBH4s4s", 0x45, 0, total, 0x3412, 0x4000, 64, proto, 0, src_ip, dst_ip)
    csum = ipv4_checksum(hdr)
    hdr = hdr[:10] + struct.pack("!H", csum) + hdr[12:]
    return hdr + payload


def build_udp(src_ip: bytes, src_port: int, dst_ip: bytes, dst_port: int, data: bytes) -> bytes:
    ulen = 8 + len(data)
    hdr = struct.pack("!HHHH", src_port, dst_port, ulen, 0)
    csum = l4_checksum(src_ip, dst_ip, 17, hdr + data)
    hdr = struct.pack("!HHHH", src_port, dst_port, ulen, csum)
    return build_ipv4(src_ip, dst_ip, 17, hdr + data)


def build_tcp(src_ip: bytes, src_port: int, dst_ip: bytes, dst_port: int, seq: int, ack: int, flags: int, data: bytes = b"") -> bytes:
    hdr = struct.pack("!HHIIBBHHH", src_port, dst_port, seq & 0xFFFFFFFF, ack & 0xFFFFFFFF, 0x50, flags, 32768, 0, 0)
    csum = l4_checksum(src_ip, dst_ip, 6, hdr + data)
    hdr = struct.pack("!HHIIBBHHH", src_port, dst_port, seq & 0xFFFFFFFF, ack & 0xFFFFFFFF, 0x50, flags, 32768, csum, 0)
    return build_ipv4(src_ip, dst_ip, 6, hdr + data)


def slip_encode(pkt: bytes) -> bytes:
    out = bytearray([SLIP_END])
    for b in pkt:
        if b == SLIP_END:
            out.extend((SLIP_ESC, SLIP_ESC_END))
        elif b == SLIP_ESC:
            out.extend((SLIP_ESC, SLIP_ESC_ESC))
        else:
            out.append(b)
    out.append(SLIP_END)
    return bytes(out)


def create_tls13_server_context(cert_dir: str) -> ssl.SSLContext:
    cert_path = os.path.join(cert_dir, "klastos_host_cert.pem")
    key_path = os.path.join(cert_dir, "klastos_host_key.pem")
    if not (os.path.exists(cert_path) and os.path.exists(key_path)):
        subprocess.run(
            [
                "openssl",
                "req",
                "-x509",
                "-newkey",
                "ec",
                "-pkeyopt",
                "ec_paramgen_curve:prime256v1",
                "-keyout",
                key_path,
                "-out",
                cert_path,
                "-days",
                "3650",
                "-nodes",
                "-subj",
                "/CN=klastos.host",
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
    ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    ctx.minimum_version = ssl.TLSVersion.TLSv1_3
    ctx.maximum_version = ssl.TLSVersion.TLSv1_3
    ctx.set_ecdh_curve("prime256v1")
    ctx.load_cert_chain(certfile=cert_path, keyfile=key_path)
    return ctx


class LocalTcpFlow:
    """User-space TCP endpoint serving HTTP (:80), OpenSSL TLS 1.3 HTTPS (:443), or host NAT."""

    def __init__(self, key, tls_ctx: ssl.SSLContext):
        self.client_ip, self.client_port, self.dst_ip, self.dst_port = key
        self.server_seq = 0x10203040
        self.client_next_seq = 0
        self.closed = False
        self.rx_app_buf = bytearray()
        self.replied = False
        self.is_tls = self.dst_ip == GW_IP and self.dst_port == 443
        self.is_local_http = self.dst_ip == GW_IP and self.dst_port == 80
        self.in_bio = ssl.MemoryBIO() if self.is_tls else None
        self.out_bio = ssl.MemoryBIO() if self.is_tls else None
        self.ssl_obj = (
            tls_ctx.wrap_bio(self.in_bio, self.out_bio, server_side=True) if self.is_tls else None
        )
        self.handshake_done = False
        self.nat_sock = None

        if not self.is_tls and not self.is_local_http:
            try:
                s = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
                s.settimeout(2.0)
                s.connect((socket.inet_ntoa(self.dst_ip), self.dst_port))
                s.setblocking(False)
                self.nat_sock = s
            except Exception:
                self.nat_sock = None

    def send_chunks(self, send_ip_fn, payload: bytes, fin: bool = False):
        mss = 1200
        offset = 0
        while offset < len(payload):
            chunk = payload[offset : offset + mss]
            offset += len(chunk)
            is_last = offset >= len(payload)
            flags = 0x18 | (0x01 if (fin and is_last) else 0x00)  # PSH|ACK (+FIN)
            pkt = build_tcp(
                self.dst_ip,
                self.dst_port,
                self.client_ip,
                self.client_port,
                self.server_seq,
                self.client_next_seq,
                flags,
                chunk,
            )
            self.server_seq = (self.server_seq + len(chunk) + (1 if (fin and is_last) else 0)) & 0xFFFFFFFF
            send_ip_fn(pkt)
        if not payload and fin:
            pkt = build_tcp(
                self.dst_ip,
                self.dst_port,
                self.client_ip,
                self.client_port,
                self.server_seq,
                self.client_next_seq,
                0x11,  # FIN|ACK
            )
            self.server_seq = (self.server_seq + 1) & 0xFFFFFFFF
            send_ip_fn(pkt)

    def flush_tls_out(self, send_ip_fn, fin: bool = False):
        pending = self.out_bio.read()
        if pending or fin:
            self.send_chunks(send_ip_fn, pending, fin=fin)

    def on_segment(self, seq: int, flags: int, data: bytes, send_ip_fn):
        if flags & 0x04:  # RST
            self.close()
            return

        if flags & 0x02:  # SYN
            if not self.is_tls and not self.is_local_http and self.nat_sock is None:
                rst = build_tcp(self.dst_ip, self.dst_port, self.client_ip, self.client_port, 0, seq + 1, 0x14)
                send_ip_fn(rst)
                self.closed = True
                return
            self.client_next_seq = (seq + 1) & 0xFFFFFFFF
            synack = build_tcp(
                self.dst_ip,
                self.dst_port,
                self.client_ip,
                self.client_port,
                self.server_seq,
                self.client_next_seq,
                0x12,  # SYN|ACK
            )
            self.server_seq = (self.server_seq + 1) & 0xFFFFFFFF
            send_ip_fn(synack)
            return

        if data:
            if seq == self.client_next_seq:
                self.client_next_seq = (self.client_next_seq + len(data)) & 0xFFFFFFFF
                ack_pkt = build_tcp(
                    self.dst_ip,
                    self.dst_port,
                    self.client_ip,
                    self.client_port,
                    self.server_seq,
                    self.client_next_seq,
                    0x10,
                )
                send_ip_fn(ack_pkt)
                self.on_data(data, send_ip_fn)
            else:
                # Re-ACK expected sequence number on out-of-order/retransmit
                dup_ack = build_tcp(
                    self.dst_ip,
                    self.dst_port,
                    self.client_ip,
                    self.client_port,
                    self.server_seq,
                    self.client_next_seq,
                    0x10,
                )
                send_ip_fn(dup_ack)

        if flags & 0x01:  # FIN
            self.client_next_seq = (self.client_next_seq + 1) & 0xFFFFFFFF
            fin_ack = build_tcp(
                self.dst_ip,
                self.dst_port,
                self.client_ip,
                self.client_port,
                self.server_seq,
                self.client_next_seq,
                0x10,
            )
            send_ip_fn(fin_ack)
            if not self.closed:
                self.send_chunks(send_ip_fn, b"", fin=True)
                self.close()

    def on_data(self, data: bytes, send_ip_fn):
        if self.is_local_http:
            self.rx_app_buf.extend(data)
            if b"\r\n\r\n" in self.rx_app_buf and not self.replied:
                self.replied = True
                req_line = bytes(self.rx_app_buf).splitlines()[0].decode("latin1", errors="replace")
                if req_line.startswith("GET /architecture"):
                    body = (
                        "<html><head><title>KlastOS Actor Architecture (HTTP)</title></head>\n"
                        "<body>\n"
                        "<div id=\"cookie-banner\">Cookie Tracker Banner</div>\n"
                        "<h1>Actor Microkernel Deep-Dive</h1>\n"
                        f"<p>Request: <code>{req_line}</code></p>\n"
                        "<blockquote>Pure message-passing isolation across Storage, Net, Editor &amp; Browser.</blockquote>\n"
                        "<p>Return to <a href=\"/\">KlastOS SLIP HTTP Home</a>.</p>\n"
                        "</body></html>\n"
                    ).encode("utf-8")
                else:
                    body = (
                        "<html><head><title>KlastOS SLIP HTTP</title>"
                        "<script>window.__tracker = 1;</script></head>\n"
                        "<body>\n"
                        "<div id=\"cookie-banner\">Accept Cookies!</div>\n"
                        "<h1>KlastOS Host SLIP Bridge (HTTP/1.1)</h1>\n"
                        f"<p>Request: <code>{req_line}</code></p>\n"
                        "<blockquote>Delivered over real SLIP-UART1 + smoltcp TCP/IP between QEMU and macOS.</blockquote>\n"
                        "<ul><li>Read <a href=\"/architecture?utm_source=http_home&amp;fbclid=111\">Actor Architecture</a></li></ul>\n"
                        "</body></html>\n"
                    ).encode("utf-8")
                hdr = (
                    "HTTP/1.1 200 OK\r\n"
                    "Server: KlastOS-SLIP-Bridge/0.4 (macOS)\r\n"
                    "Content-Type: text/html; charset=utf-8\r\n"
                    f"Content-Length: {len(body)}\r\n"
                    "Connection: close\r\n\r\n"
                ).encode("ascii")
                self.send_chunks(send_ip_fn, hdr + body, fin=True)
                self.closed = True
        elif self.is_tls:
            self.in_bio.write(data)
            if not self.handshake_done:
                try:
                    self.ssl_obj.do_handshake()
                    self.handshake_done = True
                except ssl.SSLWantReadError:
                    pass
                except ssl.SSLError:
                    self.flush_tls_out(send_ip_fn, fin=True)
                    self.closed = True
                    return
                self.flush_tls_out(send_ip_fn, fin=False)

            if self.handshake_done:
                while True:
                    try:
                        chunk = self.ssl_obj.read(4096)
                        if not chunk:
                            break
                        self.rx_app_buf.extend(chunk)
                    except ssl.SSLWantReadError:
                        break
                    except ssl.SSLError:
                        break
                self.flush_tls_out(send_ip_fn, fin=False)

                if b"\r\n\r\n" in self.rx_app_buf and not self.replied:
                    self.replied = True
                    req_line = bytes(self.rx_app_buf).splitlines()[0].decode("latin1", errors="replace")
                    cipher_info = self.ssl_obj.cipher()
                    cipher_name = cipher_info[0] if cipher_info else "TLS_AES_128_GCM_SHA256"
                    if req_line.startswith("GET /architecture"):
                        body = (
                            "<html><head><title>KlastOS TLS 1.3 Architecture</title></head>\n"
                            "<body>\n"
                            "<div class=\"cookie-consent\">GDPR Tracker</div>\n"
                            "<h1>Encrypted Actor Architecture</h1>\n"
                            f"<p>Cipher: <code>{cipher_name}</code> | Request: <code>{req_line}</code></p>\n"
                            "<blockquote>Fetched asynchronously over TLS 1.3 via NetActor and rendered by KlastBrowserActor.</blockquote>\n"
                            "<p>Back to <a href=\"/\">TLS 1.3 Home</a>.</p>\n"
                            "</body></html>\n"
                        ).encode("utf-8")
                    else:
                        body = (
                            "<html><head><title>KlastOS TLS 1.3</title>"
                            "<style>.ad { display: block; }</style>"
                            "<script>trackUser();</script></head>\n"
                            "<body>\n"
                            "<div id=\"cookie-banner\">We value your privacy (427 partners)!</div>\n"
                            "<h1>KlastOS End-to-End TLS 1.3 Verified!</h1>\n"
                            f"<p>Cipher Suite: <code>{cipher_name}</code> (TLSv1.3)</p>\n"
                            f"<p>Encrypted Request: <code>{req_line}</code></p>\n"
                            "<blockquote>Cryptographic stack: embedded-tls + BCM283x HRNG + smoltcp over SLIP-UART1.</blockquote>\n"
                            "<h2>Explore Next</h2>\n"
                            "<ul>\n"
                            "<li><a href=\"/architecture?utm_source=tls_portal&amp;fbclid=deadbeef\">TLS 1.3 Architecture Subpage</a></li>\n"
                            "<li><a href=\"https://en.wikipedia.org/wiki/Microkernel?utm_medium=portal&amp;gclid=777\">Wikipedia: Microkernel</a></li>\n"
                            "</ul>\n"
                            "<pre>klast https://klastos.host/</pre>\n"
                            "</body></html>\n"
                        ).encode("utf-8")
                    hdr = (
                        "HTTP/1.1 200 OK\r\n"
                        "Server: KlastOS-TLS13-Bridge/0.4 (OpenSSL)\r\n"
                        "Content-Type: text/html; charset=utf-8\r\n"
                        f"Content-Length: {len(body)}\r\n"
                        "Connection: close\r\n\r\n"
                    ).encode("ascii")
                    self.ssl_obj.write(hdr + body)
                    try:
                        self.ssl_obj.unwrap()
                    except ssl.SSLWantReadError:
                        pass
                    except ssl.SSLError:
                        pass
                    self.flush_tls_out(send_ip_fn, fin=True)
                    self.closed = True
        elif self.nat_sock is not None:
            try:
                self.nat_sock.sendall(data)
            except Exception:
                self.send_chunks(send_ip_fn, b"", fin=True)
                self.close()

    def poll_nat(self, send_ip_fn):
        if self.nat_sock is None or self.closed:
            return
        try:
            r, _, _ = select.select([self.nat_sock], [], [], 0)
            if r:
                chunk = self.nat_sock.recv(4096)
                if chunk:
                    self.send_chunks(send_ip_fn, chunk, fin=False)
                else:
                    self.send_chunks(send_ip_fn, b"", fin=True)
                    self.close()
        except Exception:
            self.close()

    def close(self):
        self.closed = True
        if self.nat_sock is not None:
            try:
                self.nat_sock.close()
            except Exception:
                pass
            self.nat_sock = None


def parse_dns_qname(data: bytes, offset: int = 12):
    labels = []
    idx = offset
    while idx < len(data):
        ln = data[idx]
        if ln == 0:
            return ".".join(labels), idx + 1
        idx += 1
        labels.append(data[idx : idx + ln].decode("ascii", errors="ignore"))
        idx += ln
    return "", len(data)


def handle_udp_packet(src_ip: bytes, dst_ip: bytes, payload: bytes, send_ip_fn):
    if len(payload) < 8:
        return
    src_port, dst_port, _ulen, _csum = struct.unpack("!HHHH", payload[:8])
    udata = payload[8:]

    # 1. DHCPv4 Server (port 67)
    if dst_port == 67 and len(udata) >= 240 and udata[236:240] == b"\x63\x82\x53\x63":
        msg_type = 0
        i = 240
        while i < len(udata):
            opt = udata[i]
            if opt == 255:
                break
            if opt == 0:
                i += 1
                continue
            olen = udata[i + 1]
            if opt == 53 and olen >= 1:
                msg_type = udata[i + 2]
            i += 2 + olen
        reply_type = 2 if msg_type == 1 else (5 if msg_type == 3 else 0)
        if reply_type == 0:
            return

        bootp = bytearray(240)
        bootp[0] = 2
        bootp[1] = 1
        bootp[2] = 6
        bootp[4:8] = udata[4:8]
        bootp[10:12] = udata[10:12]
        bootp[16:20] = CLIENT_IP
        bootp[20:24] = GW_IP
        bootp[28:44] = udata[28:44]
        bootp[236:240] = b"\x63\x82\x53\x63"
        opts = (
            bytes([53, 1, reply_type])
            + b"\x36\x04" + GW_IP
            + b"\x33\x04\x00\x00\x0e\x10"
            + b"\x01\x04\xff\xff\xff\x00"
            + b"\x03\x04" + GW_IP
            + b"\x06\x04" + DNS_IP
            + b"\xff"
        )
        pkt = build_udp(GW_IP, 67, b"\xff\xff\xff\xff", src_port, bytes(bootp) + opts)
        send_ip_fn(pkt)

    # 2. DNS Server (port 53)
    elif dst_port == 53 and len(udata) >= 12:
        qname, qend = parse_dns_qname(udata, 12)
        if qend + 4 > len(udata):
            return
        qsection = udata[12 : qend + 4]
        resolved = GW_IP
        if qname.lower() not in ("klastos.host", "klastos.local", "localhost", "gateway.local"):
            try:
                infos = socket.getaddrinfo(qname, None, socket.AF_INET)
                if infos:
                    resolved = socket.inet_aton(infos[0][4][0])
            except Exception:
                resolved = GW_IP
        ans = (
            udata[0:2]
            + b"\x81\x80\x00\x01\x00\x01\x00\x00\x00\x00"
            + qsection
            + b"\xc0\x0c\x00\x01\x00\x01\x00\x00\x00\x3c\x00\x04"
            + resolved
        )
        send_ip_fn(build_udp(dst_ip, 53, src_ip, src_port, ans))

    # 3. SNTPv4 Server (port 123)
    elif dst_port == 123 and len(udata) >= 48:
        ntp_epoch = int(time.time()) + 2208988800
        ntp = bytearray(48)
        ntp[0] = 0x24  # LI=0, VN=4, Mode=4 (Server)
        ntp[1] = 1
        ntp[24:32] = udata[40:48]
        struct.pack_into("!I", ntp, 32, ntp_epoch & 0xFFFFFFFF)
        struct.pack_into("!I", ntp, 40, ntp_epoch & 0xFFFFFFFF)
        send_ip_fn(build_udp(dst_ip, 123, src_ip, src_port, bytes(ntp)))


def run_slip_loop(rx_fd: int, tx_fd: int, cert_dir: str):
    tls_ctx = create_tls13_server_context(cert_dir)
    flows = {}
    rx_buf = bytearray()
    in_esc = False

    def send_ip(pkt: bytes):
        framed = slip_encode(pkt)
        view = memoryview(framed)
        sent = 0
        while sent < len(view):
            try:
                n = os.write(tx_fd, view[sent:])
                sent += n
            except BlockingIOError:
                time.sleep(0.001)

    # Announce host SLIP presence immediately and periodically until guest attaches
    last_keepalive = 0.0

    while True:
        now = time.monotonic()
        if now - last_keepalive >= 0.25:
            try:
                os.write(tx_fd, bytes([SLIP_END]))
            except OSError:
                break
            last_keepalive = now

        for k, fl in list(flows.items()):
            fl.poll_nat(send_ip)
            if fl.closed:
                del flows[k]

        r, _, _ = select.select([rx_fd], [], [], 0.02)
        if not r:
            continue
        try:
            chunk = os.read(rx_fd, 8192)
        except BlockingIOError:
            continue
        if not chunk:
            break

        for b in chunk:
            if b == SLIP_END:
                in_esc = False
                if len(rx_buf) >= 20:
                    pkt = bytes(rx_buf)
                    rx_buf.clear()
                    ihl = (pkt[0] & 0x0F) * 4
                    if (pkt[0] >> 4) == 4 and len(pkt) >= ihl:
                        proto = pkt[9]
                        src_ip = pkt[12:16]
                        dst_ip = pkt[16:20]
                        payload = pkt[ihl:]
                        if proto == 1 and len(payload) >= 8 and payload[0] == 8:
                            reply_icmp = bytearray(payload)
                            reply_icmp[0] = 0
                            reply_icmp[2:4] = b"\x00\x00"
                            csum = ipv4_checksum(bytes(reply_icmp))
                            struct.pack_into("!H", reply_icmp, 2, csum)
                            send_ip(build_ipv4(dst_ip, src_ip, 1, bytes(reply_icmp)))
                        elif proto == 17:
                            handle_udp_packet(src_ip, dst_ip, payload, send_ip)
                        elif proto == 6 and len(payload) >= 20:
                            sport, dport, seq, _ack, doff_res, flags = struct.unpack(
                                "!HHIIBB", payload[:14]
                            )
                            doff = (doff_res >> 4) * 4
                            tdata = payload[doff:] if len(payload) >= doff else b""
                            key = (src_ip, sport, dst_ip, dport)
                            if (flags & 0x02) and key in flows:
                                flows[key].close()
                                del flows[key]
                            if key not in flows:
                                if not (flags & 0x02):
                                    continue
                                flows[key] = LocalTcpFlow(key, tls_ctx)
                            flows[key].on_segment(seq, flags, tdata, send_ip)
                            if flows[key].closed:
                                del flows[key]
                else:
                    rx_buf.clear()
            elif b == SLIP_ESC:
                in_esc = True
            else:
                if in_esc:
                    in_esc = False
                    b = SLIP_END if b == SLIP_ESC_END else (SLIP_ESC if b == SLIP_ESC_ESC else b)
                if len(rx_buf) < 2048:
                    rx_buf.append(b)
                else:
                    rx_buf.clear()


def main():
    parser = argparse.ArgumentParser(description="KlastOS SLIP-over-UART1 Host Gateway & TLS 1.3 Server")
    parser.add_argument(
        "--pipe",
        required=True,
        help="FIFO base path passed to QEMU `-serial pipe:<path>` (creates <path>.in and <path>.out)",
    )
    args = parser.parse_args()

    in_fifo = f"{args.pipe}.in"
    out_fifo = f"{args.pipe}.out"
    for p in (in_fifo, out_fifo):
        if not os.path.exists(p):
            os.mkfifo(p)

    print(f"[slip-gateway] Waiting for QEMU `-serial pipe:{args.pipe}` connection...")
    # QEMU opens `.in` for reading and `.out` for writing; host opens in matching order.
    tx_fd = os.open(in_fifo, os.O_WRONLY)
    rx_fd = os.open(out_fifo, os.O_RDONLY | os.O_NONBLOCK)
    print("[slip-gateway] Connected! DHCP=10.0.2.15/24 GW=10.0.2.2 HTTP=:80 TLS1.3=:443 (https://klastos.host/)")

    with tempfile.TemporaryDirectory(prefix="klastos_tls_") as cert_dir:
        try:
            run_slip_loop(rx_fd, tx_fd, cert_dir)
        except KeyboardInterrupt:
            pass
        finally:
            os.close(rx_fd)
            os.close(tx_fd)


if __name__ == "__main__":
    main()
