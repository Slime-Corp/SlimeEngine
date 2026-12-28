#!/usr/bin/env python3
"""Serve the repository on this machine alone, so that a browser can open the mock-ups.

The mock-ups load the editor's fonts and icons from `crates/slime-look/look/`, which a browser refuses
to a page opened as a file. Run it from anywhere:

    python3 docs/mockups/editor/tools/serve.py [port]

then open http://127.0.0.1:<port>/docs/mockups/editor/ (the port is 47311 unless given).
Nothing is cached, so a reload always shows the files as they are.
"""

import functools
import http.server
import pathlib
import sys


class Handler(http.server.SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header("Cache-Control", "no-store")
        super().end_headers()

    def log_message(self, *_):
        pass


def main():
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 47311
    root = pathlib.Path(__file__).resolve().parents[4]
    handler = functools.partial(Handler, directory=str(root))
    with http.server.ThreadingHTTPServer(("127.0.0.1", port), handler) as server:
        print(f"http://127.0.0.1:{port}/docs/mockups/editor/")
        server.serve_forever()


if __name__ == "__main__":
    main()
