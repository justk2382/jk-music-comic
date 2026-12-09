# Thuộc: MOBILE (công cụ dựng). Làm: ghép tools/mobile_worker/worker_core.js + web/mobile/* thành MỘT file tools/mobile_worker/worker.js để dán vào Cloudflare Worker. Không làm: triển khai lên mạng.
import base64, json, os
R = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
M = os.path.join(R, "web", "mobile")
TYPES = {".html": "text/html; charset=utf-8", ".css": "text/css; charset=utf-8", ".js": "text/javascript; charset=utf-8", ".webmanifest": "application/manifest+json", ".png": "image/png"}
ROUTE = {"index.html": "/"}


def build():
    a = {}
    for n in sorted(os.listdir(M)):
        ext = os.path.splitext(n)[1]
        if ext not in TYPES: continue
        raw = open(os.path.join(M, n), "rb").read()
        e = {"c": TYPES[ext]}
        if ext == ".png": e["b"] = base64.b64encode(raw).decode()
        else: e["t"] = raw.decode("utf-8")
        a[ROUTE.get(n, "/" + n)] = e
    core = open(os.path.join(R, "tools", "mobile_worker", "worker_core.js"), encoding="utf-8").read()
    out = "/* FILE SINH TỰ ĐỘNG bởi tools/build_mobile_worker.py: không sửa tay. */\nconst ASSETS = " + json.dumps(a, ensure_ascii=False) + ";\n" + core
    open(os.path.join(R, "tools", "mobile_worker", "worker.js"), "w", encoding="utf-8", newline="\n").write(out)
    return len(out)


if __name__ == "__main__":
    print("worker.js:", build(), "ký tự")
