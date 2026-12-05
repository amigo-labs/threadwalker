"""Kleiner MCP-Client über stdio (JSON-RPC, eine Nachricht pro Zeile)."""
import json, subprocess

class Mcp:
    def __init__(self, binary, workspace):
        self.p = subprocess.Popen([binary, "--workspace", workspace], stdin=subprocess.PIPE,
                                  stdout=subprocess.PIPE, text=True)
        self.id = 0
        self.rpc("initialize", {"protocolVersion": "2024-11-05", "capabilities": {},
                                "clientInfo": {"name": "sprite-script", "version": "0"}})
        self.notify("notifications/initialized")

    def notify(self, method, params=None):
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "method": method, "params": params or {}}) + "\n")
        self.p.stdin.flush()

    def rpc(self, method, params=None):
        self.id += 1
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.id, "method": method,
                                       "params": params or {}}) + "\n")
        self.p.stdin.flush()
        while True:
            line = self.p.stdout.readline()
            if not line:
                raise RuntimeError("Server beendet")
            msg = json.loads(line)
            if msg.get("id") == self.id:
                if "error" in msg:
                    raise RuntimeError(msg["error"])
                return msg["result"]

    def tool(self, tool_name, **args):
        r = self.rpc("tools/call", {"name": tool_name, "arguments": args})
        if r.get("isError"):
            raise RuntimeError(f"{tool_name}: {r['content']}")
        return r

    def close(self):
        self.p.stdin.close()
        self.p.wait(timeout=10)
