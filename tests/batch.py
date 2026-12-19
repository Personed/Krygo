"""Force two requests to overlap, finish them in reverse order, then go offline."""
import http.server
from pathlib import Path
import subprocess
import tempfile
import threading

from server import CLI


def exercise(root):
    both = threading.Barrier(2, timeout=6)
    second = threading.Event()
    completed = []

    class Handler(http.server.BaseHTTPRequestHandler):
        def log_message(self, *args):
            pass

        def do_GET(self):
            both.wait()
            if self.path == "/first":
                assert second.wait(timeout=5)
            self.send_response(200)
            self.end_headers()
            self.wfile.write(self.path.encode())
            completed.append(self.path)
            second.set()

    source = r'''
import std::http
import std::task
fn load(path:String)->Result<String,String> uses Network {
    let res=http::get("ORIGIN{path}")?
    return Ok(res.body)
}
fn main() uses Network,Console {
    match task::try_map(["/first","/second"],2,load){
        Ok(items)=>{for item in items {print(item)}}
        Err(message)=>{print(message)}
    }
}
'''
    def run(*args):
        return subprocess.run([CLI, *args], cwd=root, capture_output=True, text=True,
                              check=True, timeout=60).stdout

    with http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler) as httpd:
        origin = f"http://127.0.0.1:{httpd.server_port}"
        (root / "main.kg").write_text(source.replace("ORIGIN", origin))
        assert "Network denied" in run("run")
        threading.Thread(target=httpd.serve_forever, daemon=True).start()
        try:
            live = run("run", "--allow-net", origin, "--record", "network.ktr")
            assert live == "/first\n/second\n", live
            assert completed == ["/second", "/first"], completed
        finally:
            httpd.shutdown()
    assert run("replay", "main.kg", "network.ktr") == live
    print("Network batch: exact origin grant, overlapping requests, ordered results, offline replay")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as temp:
        exercise(Path(temp))
