"""Build a TLS server, verify its certificate and replay it without secrets."""
import os
from pathlib import Path
import socket
import ssl
import subprocess
import tempfile

from server import ADDR, CLI, replay


def exercise(root):
    file = root / "server.kg"
    file.write_text(Path("examples/server.kg").read_text(encoding="utf-8").replace(
        ':8080", 0,', ':0", 2,'), encoding="utf-8")
    binary = root / ("app.exe" if os.name == "nt" else "app")
    subprocess.run([CLI, "build", file, "--tls", "-o", binary], check=True, timeout=300)
    key = root / "secret.pem"
    cert = root / "chain.pem"
    config = root / "request.cnf"
    config.write_text("[req]\nprompt = no\ndistinguished_name = dn\nx509_extensions = ext\n"
                      "[dn]\nCN = localhost\n[ext]\nsubjectAltName = DNS:localhost\n"
                      "basicConstraints = critical,CA:TRUE\n")
    subprocess.run(["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes",
                    "-days", "1", "-config", config, "-keyout", key, "-out", cert],
                   check=True, capture_output=True, timeout=30)
    tls = ["--tls-cert", cert, "--tls-key", key]
    for args in [[], tls[:2], [*tls[:3], cert]]:
        rejected = subprocess.run([binary, *args], cwd=root, capture_output=True, timeout=5)
        assert rejected.returncode and b"TLS" in rejected.stderr, rejected
    denied = subprocess.run([binary, *tls], cwd=root, capture_output=True, timeout=5)
    assert b"Listen denied" in denied.stdout, denied
    ctx = ssl.create_default_context(cafile=str(cert))
    ctx.set_alpn_protocols(["http/1.1"])
    server = subprocess.Popen([binary, *tls, "--allow-listen", ADDR, "--record", "http.ktr"],
                              cwd=root, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    try:
        line = server.stderr.readline().decode()
        assert line.startswith("krygo: listening on https://127.0.0.1:"), line
        addr = ("127.0.0.1", int(line.rsplit(":", 1)[1]))
        request = b"GET /health HTTP/1.1\r\nHost: localhost\r\n\r\n"
        with socket.create_connection(addr, timeout=5) as sock:
            sock.sendall(request)
            try:
                assert b"HTTP/" not in sock.recv(4096)
            except ConnectionResetError:
                pass
        with socket.create_connection(addr, timeout=5) as sock:
            with ctx.wrap_socket(sock, server_hostname="localhost") as secure:
                assert secure.version() == "TLSv1.3"
                assert secure.selected_alpn_protocol() == "http/1.1"
                secure.sendall(request)
                with secure.makefile("rb") as stream:
                    response = stream.read()
                assert response.startswith(b"HTTP/1.1 200 ") and response.endswith(b'{"ok":true}'), response
        out, err = server.communicate(timeout=5)
        assert server.returncode == 0 and out.strip() == b"Served 2 requests", (out, err)
    finally:
        if server.poll() is None:
            server.kill()
            server.wait()
    entries = (root / "http.ktr").read_text().splitlines()[1:]
    trace = b"".join(bytes.fromhex(line.split("\t")[1]) for line in entries)
    assert key.name.encode() not in trace and key.read_bytes().splitlines()[1] not in trace
    cert.unlink()
    key.unlink()
    replay(root, file, out)
    print("HTTPS: TLS 1.3, ALPN, grants, no plaintext fallback, credential-free replay")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as temp:
        exercise(Path(temp))
