#!/usr/bin/env python3
"""Static server for a LOCAL development build of the game (the harness's "Open my village" target).

    python3 serve.py <web-dist folder> <port-file>

Binds 127.0.0.1 on a free port and writes the port to <port-file>. Serves .wasm as application/wasm.
Give it only a development build (tools/check-build-url.sh --dev passes): never a production build.
"""
import functools
import http.server
import sys

DIR, PORT_FILE = sys.argv[1], sys.argv[2]


class H(http.server.SimpleHTTPRequestHandler):
    extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map, ".wasm": "application/wasm",
                      ".js": "text/javascript", ".mjs": "text/javascript", ".json": "application/json"}

    def log_message(self, *a):
        pass


srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(H, directory=DIR))
with open(PORT_FILE, "w") as f:
    f.write(str(srv.server_address[1]))
srv.serve_forever()
