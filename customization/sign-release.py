import base64
import hashlib
import os
from pathlib import Path
from cryptography.hazmat.primitives import serialization
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey

folder = Path("dist")
files = sorted([*folder.glob("*.zip"), *folder.glob("*.msi")])
if sorted(p.suffix for p in files) != [".msi", ".zip"]:
    raise SystemExit("Expected one portable archive and one installer")
manifest = "".join(f"{hashlib.sha256(p.read_bytes()).hexdigest()}  {p.name}\n" for p in files).encode()
key = Ed25519PrivateKey.from_private_bytes(base64.b64decode(os.environ["UPDATE_SIGNING_KEY"], validate=True))
public = key.public_key().public_bytes(serialization.Encoding.Raw, serialization.PublicFormat.Raw).hex()
if public != Path("assets/update-public-key.hex").read_text().strip():
    raise SystemExit("Signing key does not match the application")
(folder / "checksums.txt").write_bytes(manifest)
signature = key.sign(manifest)
key.public_key().verify(signature, manifest)
(folder / "checksums.txt.sig").write_bytes(signature)
