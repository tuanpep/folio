#!/usr/bin/env bash
# End-to-end check against a running Folio API.
set -euo pipefail

BASE="${BASE:-http://127.0.0.1:8080}"

echo "== health =="
curl -fsS "$BASE/api/health"
echo

echo "== create =="
CREATE=$(curl -fsS -X POST "$BASE/api/admin/posts" \
  -H 'content-type: application/json' \
  -d '{"title":"Smoke test note","subtitle":"Recorded locally","body_markdown":"A sentence worth keeping.\n\n- The cover is generated\n","tags":["Smoke","Rust"],"theme":"ink"}')
echo "$CREATE" | head -c 500
echo
ID=$(printf '%s' "$CREATE" | python3 -c 'import json,sys; print(json.load(sys.stdin)["id"])')
SLUG=$(printf '%s' "$CREATE" | python3 -c 'import json,sys; print(json.load(sys.stdin)["slug"])')
COVER=$(printf '%s' "$CREATE" | python3 -c 'import json,sys; print(json.load(sys.stdin)["cover_image_url"])')

echo "== cover $COVER =="
curl -fsS -D - -o /tmp/folio-smoke-cover.png "$BASE$COVER" | head -n 8
python3 - <<'PY'
data = open("/tmp/folio-smoke-cover.png","rb").read()
assert data[:8] == b"\x89PNG\r\n\x1a\n"
w = int.from_bytes(data[16:20], "big")
h = int.from_bytes(data[20:24], "big")
print(f"png {w}x{h} bytes={len(data)}")
assert (w, h) == (1200, 630)
PY

echo "== publish =="
PUB=$(curl -fsS -X POST "$BASE/api/admin/posts/$ID/publish")
printf '%s' "$PUB" | python3 -c 'import json,sys; d=json.load(sys.stdin); assert d["status"]=="published"; print(d["status"], d["slug"])'

echo "== public =="
curl -fsS "$BASE/api/posts/$SLUG" | python3 -c 'import json,sys; d=json.load(sys.stdin); assert d["status"]=="published"; print(d["title"], d["slug"])'
curl -fsS "$BASE/api/tags" | python3 -c 'import json,sys; d=json.load(sys.stdin); assert any(t["name"]=="Rust" for t in d["tags"]); print("tags", len(d["tags"]))'

if [ -n "${BOT_API_TOKEN:-}" ]; then
  echo "== bot =="
  curl -fsS -H "authorization: Bearer $BOT_API_TOKEN" "$BASE/api/bot/posts?limit=5" \
    | python3 -c 'import json,sys; d=json.load(sys.stdin); print("bot posts", d["total"])'
else
  echo "== bot (token unset, expect 503) =="
  code=$(curl -s -o /dev/null -w '%{http_code}' "$BASE/api/bot/posts")
  echo "status $code"
  test "$code" = "503"
fi

echo "smoke ok"
