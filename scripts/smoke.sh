#!/usr/bin/env bash
# End-to-end check against a running Folio API (dry-run, no Facebook credentials).
set -euo pipefail

BASE="${BASE:-http://127.0.0.1:8080}"

echo "== health =="
curl -fsS "$BASE/api/health"
echo

echo "== create =="
CREATE=$(curl -fsS -X POST "$BASE/api/admin/posts" \
  -H 'content-type: application/json' \
  -d '{"title":"Smoke test note","subtitle":"Recorded without credentials","body_markdown":"A sentence worth posting.\n\n- The cover is generated\n- The caption is editable\n","tags":["Smoke","Rust"],"theme":"ink"}')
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

echo "== enhance =="
ENH=$(curl -fsS -X POST "$BASE/api/admin/enhance" \
  -H 'content-type: application/json' \
  -d "{\"title\":\"Smoke test note\",\"subtitle\":\"Recorded without credentials\",\"body_markdown\":\"A sentence worth posting.\\n\\n- The cover is generated\\n\",\"tags\":[\"Smoke\"],\"canonical_url\":\"http://localhost:3000/posts/$SLUG\"}")
printf '%s' "$ENH" | python3 -c 'import json,sys; d=json.load(sys.stdin); print(d["source"]); assert "Key takeaway:" in d["full_text"]; assert "http://localhost:3000/posts/" in d["full_text"]; print(d["full_text"][:240])'
COPY=$(printf '%s' "$ENH" | python3 -c 'import json,sys; print(json.load(sys.stdin)["full_text"])')

echo "== publish dry-run =="
BODY=$(python3 -c 'import json,sys; print(json.dumps({"when":"now","publish_to_facebook":True,"social_copy":sys.argv[1]}))' "$COPY")
PUB=$(curl -fsS -X POST "$BASE/api/admin/posts/$ID/publish" -H 'content-type: application/json' -d "$BODY")
printf '%s' "$PUB" | python3 -c '
import json,sys
d=json.load(sys.stdin)
social=d["social"]
print("post", d["status"], "social", social["status"])
assert d["status"]=="published"
assert social["status"]=="dry_run"
url=social["payload"]["url"]
print(url)
assert url=="https://graph.facebook.com/v21.0/{page_id}/photos"
assert social["payload"]["fields"]["published"]=="true"
assert "access_token" not in social["payload"]["fields"]
assert social["attempts"][0]["success"] is True
'

echo "== public =="
curl -fsS "$BASE/api/posts/$SLUG" | python3 -c 'import json,sys; d=json.load(sys.stdin); assert d["status"]=="published"; print(d["title"], d["slug"])'

echo "smoke ok"
