import http.server
import sys
import socketserver


class Handler(http.server.BaseHTTPRequestHandler):
    protocol_version = 'HTTP/1.1'

    def do_GET(self):
        body = b'{"service":"vertice","ok":true}'
        self.send_response(200 if self.path == "/health" else 404)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args):
        pass


class LoopbackServer(http.server.ThreadingHTTPServer):
    request_queue_size = 128

    def server_bind(self):
        # Explicit IPv4 addresses need no reverse DNS during startup.
        socketserver.TCPServer.server_bind(self)
        self.server_name, self.server_port = self.server_address


with LoopbackServer(("127.0.0.1", 0), Handler) as server:
    print("127.0.0.1:" + str(server.server_port), file=sys.stderr, flush=True)
    server.serve_forever()
