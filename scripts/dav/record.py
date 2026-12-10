#!/usr/bin/env python3
"""Records what a real CalDAV/CardDAV app asks Picacho's server for apps on
this device, and what it answers, for replaying in tests
(`src/sync/dav_server/tests.rs`, fixtures in `tests/fixtures/dav/`).

Sits between the app and the server: the app connects to LISTEN, each
request goes on to TARGET, and every exchange is appended to OUT as a line
of JSON. Credentials (Authorization) aren't kept.

    python3 -I scripts/dav/record.py LISTEN_PORT TARGET_PORT OUT.jsonl

The server is the ignored test `serve_for_recording_an_app`
(src/manage/dav_server_tests.rs), which writes the app's password. For an
app on an Android emulator, `adb reverse tcp:LISTEN_PORT tcp:LISTEN_PORT`
and give it http://127.0.0.1:LISTEN_PORT/dav/.

Then `scripts/dav/fixture.py` turns the recording into a fixture.
"""
import http.client
import http.server
import json
import sys
import threading

LISTEN = int(sys.argv[1])
TARGET = int(sys.argv[2])
OUT = sys.argv[3]
KEPT_REQUEST = ("depth", "if-match", "if-none-match", "content-type", "prefer", "brief")
KEPT_RESPONSE = ("etag", "content-type", "location", "dav")
lock = threading.Lock()


class Recorder(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def handle_any(self):
        length = int(self.headers.get("Content-Length") or 0)
        body = self.rfile.read(length) if length else b""
        upstream = http.client.HTTPConnection("127.0.0.1", TARGET, timeout=60)
        # The server takes only its own address (`loopback_host`).
        headers = {k: v for k, v in self.headers.items() if k.lower() not in ("connection", "host")}
        headers["Host"] = f"127.0.0.1:{TARGET}"
        upstream.request(self.command, self.path, body=body, headers=headers)
        answer = upstream.getresponse()
        data = answer.read()
        record = {
            "method": self.command,
            "path": self.path,
            "request": {k.lower(): v for k, v in self.headers.items() if k.lower() in KEPT_REQUEST},
            "body": body.decode("utf-8", "replace"),
            "status": answer.status,
            "response": {k.lower(): v for k, v in answer.getheaders() if k.lower() in KEPT_RESPONSE},
            "answer": data.decode("utf-8", "replace"),
            "agent": self.headers.get("User-Agent", ""),
        }
        with lock, open(OUT, "a", encoding="utf-8") as f:
            f.write(json.dumps(record) + "\n")
        self.send_response(answer.status)
        for k, v in answer.getheaders():
            if k.lower() not in ("transfer-encoding", "connection", "content-length"):
                self.send_header(k, v)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def log_message(self, *args):
        pass


for method in ("GET", "PUT", "DELETE", "OPTIONS", "HEAD", "PROPFIND", "PROPPATCH",
               "REPORT", "MKCOL", "MKCALENDAR", "MOVE", "COPY", "POST"):
    setattr(Recorder, "do_" + method, Recorder.handle_any)

http.server.ThreadingHTTPServer(("127.0.0.1", LISTEN), Recorder).serve_forever()
